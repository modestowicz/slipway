//! Feature terminals: one process in a PTY per feature, shared by several viewers. Feature `""` is the
//! project's main worktree.

use std::collections::{HashMap, VecDeque};
use std::io::{Read, Write};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, mpsc};
use std::thread;
use std::time::Duration;

use portable_pty::{ChildKiller, CommandBuilder, MasterPty, PtySize, native_pty_system};
use serde_json::json;
use tauri::{AppHandle, Manager};

use crate::{find_feature, read_config};

/// The viewer id of the desktop webview.
pub const DESKTOP: u64 = 0;

/// Output bytes kept for a viewer that attaches to a running process.
const REPLAY: usize = 256 * 1024;

/// Sends output to a viewer; false when the viewer is gone.
pub type Sender = Box<dyn Fn(Vec<u8>) -> bool + Send>;

struct Viewer {
    send: Sender,
    cols: u16,
    rows: u16,
}

struct Viewers {
    list: HashMap<u64, Viewer>,
    /// The last `REPLAY` bytes of output.
    buffer: VecDeque<u8>,
    /// The viewer that last attached, resized or typed: the PTY has its size.
    active: u64,
}

impl Viewers {
    fn send(&mut self, data: &[u8]) {
        self.list.retain(|_, v| (v.send)(data.to_vec()));
    }
}

/// A process in a PTY, one per feature.
struct Terminal {
    /// Tells this process's `terminal_exit` from a later process's in the same feature.
    id: u64,
    master: Box<dyn MasterPty + Send>,
    /// Own lock: a write blocks while the PTY's input buffer is full, which must not block other terminals.
    writer: Arc<Mutex<Box<dyn Write + Send>>>,
    killer: Box<dyn ChildKiller + Send + Sync>,
    viewers: Arc<Mutex<Viewers>>,
    /// Receives once the process has exited.
    exited: mpsc::Receiver<()>,
}

impl Terminal {
    /// Skips a resize to the PTY's current size, so switching between same-sized viewers does not redraw.
    fn resize(&self, cols: u16, rows: u16) -> Result<(), String> {
        if self.master.get_size().is_ok_and(|s| (s.cols, s.rows) == (cols, rows)) {
            return Ok(());
        }
        self.master.resize(pty_size(cols, rows)).map_err(|e| e.to_string())
    }

    /// Makes the viewer active and gives the PTY its size.
    fn activate(&self, viewers: &mut Viewers, viewer_id: u64) -> Result<(), String> {
        viewers.active = viewer_id;
        match viewers.list.get(&viewer_id) {
            Some(v) => self.resize(v.cols, v.rows),
            None => Ok(()),
        }
    }
}

/// Running terminals by `(project, feature)`; `(project, "")` is the main worktree's.
#[derive(Default)]
pub struct Terminals(Mutex<HashMap<(String, String), Terminal>>);

static NEXT_TERMINAL_ID: AtomicU64 = AtomicU64::new(1);

fn pty_size(cols: u16, rows: u16) -> PtySize {
    PtySize { cols, rows, pixel_width: 0, pixel_height: 0 }
}

/// The project's command, run through the user's shell on purpose: it is the user's own config.
fn shell_command(command: &str) -> CommandBuilder {
    if cfg!(windows) {
        let mut cmd = CommandBuilder::new("cmd");
        cmd.args(["/c", command]);
        return cmd;
    }
    let shell = std::env::var_os("SHELL").filter(|s| !s.is_empty()).unwrap_or_else(|| "/bin/sh".into());
    let mut cmd = CommandBuilder::new(shell);
    // A login and interactive shell, so the user's login PATH applies when the app starts from Finder or
    // the Dock, and so do commands, aliases and PATH set in `.zshrc` or `.bashrc`.
    cmd.args(["-l", "-i", "-c", command]);
    cmd
}

/// Starts the feature's process if none runs, else adds or replaces the viewer and replays the recent
/// output to it. The viewer becomes active. Returns the process id.
pub fn attach(
    app: &AppHandle,
    project: String,
    feature: String,
    viewer_id: u64,
    cols: u16,
    rows: u16,
    send: Sender,
) -> Result<u64, String> {
    let state = app.state::<Terminals>();
    let mut terminals = state.0.lock().unwrap();
    let key = (project, feature);
    if let Some(t) = terminals.get(&key) {
        let mut viewers = t.viewers.lock().unwrap();
        // Under the lock, so no output comes between the replay and the live output.
        if !viewers.buffer.is_empty() {
            // The buffer can start in the middle of an escape sequence.
            let mut replay = b"\x1b[0m".to_vec();
            // A full buffer was cut at an arbitrary byte: start it at the next line.
            let start = match viewers.buffer.len() {
                REPLAY => viewers.buffer.iter().position(|&b| b == b'\n').map_or(0, |i| i + 1),
                _ => 0,
            };
            replay.extend(viewers.buffer.range(start..));
            send(replay);
        }
        viewers.list.insert(viewer_id, Viewer { send, cols, rows });
        // A resize to the same size sends no SIGWINCH: a size change first makes full-screen programs redraw.
        if rows > 1 && t.master.get_size().is_ok_and(|s| (s.cols, s.rows) == (cols, rows)) {
            let _ = t.resize(cols, rows - 1);
        }
        t.activate(&mut viewers, viewer_id)?;
        return Ok(t.id);
    }
    let (project, feature) = &key;
    let command = read_config(app)?
        .terminal_commands
        .remove(project)
        .ok_or_else(|| format!("no terminal command for {project}"))?;
    let path =
        if feature.is_empty() { crate::project(app, project)?.path } else { find_feature(app, project, feature)?.path };

    let pair = native_pty_system().openpty(pty_size(cols, rows)).map_err(|e| e.to_string())?;
    let mut cmd = shell_command(&command);
    cmd.cwd(path);
    cmd.env("TERM", "xterm-256color");
    let mut child = pair.slave.spawn_command(cmd).map_err(|e| e.to_string())?;
    // Only the child keeps the slave open, so the reader ends when the child's side closes.
    drop(pair.slave);
    let mut reader = pair.master.try_clone_reader().map_err(|e| e.to_string())?;
    let writer = Arc::new(Mutex::new(pair.master.take_writer().map_err(|e| e.to_string())?));
    let id = NEXT_TERMINAL_ID.fetch_add(1, Ordering::Relaxed);
    let killer = child.clone_killer();
    let viewers = Arc::new(Mutex::new(Viewers {
        list: HashMap::from([(viewer_id, Viewer { send, cols, rows })]),
        buffer: VecDeque::new(),
        active: viewer_id,
    }));

    let out = viewers.clone();
    let reading = thread::spawn(move || {
        let mut buf = [0; 8192];
        // Raw bytes: the viewers decode them, so a character split across reads stays intact.
        while let Ok(n @ 1..) = reader.read(&mut buf) {
            let mut v = out.lock().unwrap();
            v.buffer.extend(&buf[..n]);
            let excess = v.buffer.len().saturating_sub(REPLAY);
            v.buffer.drain(..excess);
            v.send(&buf[..n]);
        }
    });
    let handle = app.clone();
    let k = key.clone();
    let out = viewers.clone();
    let (exit_tx, exited) = mpsc::channel();
    thread::spawn(move || {
        let code = child.wait().map_or(1, |s| s.exit_code());
        let _ = exit_tx.send(());
        // Dropping the master ends the reader on Windows (ConPTY); on Unix it drains what is left first.
        // Only this process: a stopped process's key may already hold a newer one.
        let state = handle.state::<Terminals>();
        let mut terminals = state.0.lock().unwrap();
        if terminals.get(&k).is_some_and(|t| t.id == id) {
            terminals.remove(&k);
        }
        drop(terminals);
        let _ = reading.join();
        // Through the viewers, not the event, so it shows after the last output.
        out.lock().unwrap().send(format!("\r\n[process exited with code {code}]\r\n").as_bytes());
        crate::phone::emit(&handle, "terminal_exit", json!({"project": k.0, "feature": k.1, "id": id, "code": code}));
    });

    // The waiter's remove blocks on this lock until the insert is done.
    terminals.insert(key, Terminal { id, master: pair.master, writer, killer, viewers, exited });
    Ok(id)
}

/// Writes input to the process. A viewer that is not active becomes active first.
pub fn write(app: &AppHandle, project: String, feature: String, viewer_id: u64, data: &[u8]) -> Result<(), String> {
    let writer = {
        let state = app.state::<Terminals>();
        let terminals = state.0.lock().unwrap();
        let t = terminals.get(&(project, feature)).ok_or("terminal not running")?;
        let mut viewers = t.viewers.lock().unwrap();
        // A failed resize must not drop the input.
        if viewers.active != viewer_id
            && let Err(e) = t.activate(&mut viewers, viewer_id)
        {
            eprintln!("resizing terminal: {e}");
        }
        t.writer.clone()
    };
    let mut writer = writer.lock().unwrap();
    writer.write_all(data).and_then(|()| writer.flush()).map_err(|e| e.to_string())
}

/// Stores the viewer's size, and resizes the PTY if the viewer is active.
pub fn resize(
    app: &AppHandle,
    project: String,
    feature: String,
    viewer_id: u64,
    cols: u16,
    rows: u16,
) -> Result<(), String> {
    let state = app.state::<Terminals>();
    let terminals = state.0.lock().unwrap();
    let t = terminals.get(&(project, feature)).ok_or("terminal not running")?;
    let mut viewers = t.viewers.lock().unwrap();
    if let Some(v) = viewers.list.get_mut(&viewer_id) {
        (v.cols, v.rows) = (cols, rows);
    }
    // An active viewer that is gone does not keep the PTY at its size.
    if viewers.active == viewer_id || !viewers.list.contains_key(&viewers.active) {
        t.activate(&mut viewers, viewer_id)
    } else {
        Ok(())
    }
}

/// Removes the viewer; the process keeps running.
pub fn detach(app: &AppHandle, project: String, feature: String, viewer_id: u64) {
    if let Some(t) = app.state::<Terminals>().0.lock().unwrap().get(&(project, feature)) {
        t.viewers.lock().unwrap().list.remove(&viewer_id);
    }
}

/// Kills the feature's process and waits up to 5 seconds for it to exit.
pub fn stop(app: &AppHandle, project: String, feature: String) {
    let terminal = app.state::<Terminals>().0.lock().unwrap().remove(&(project, feature));
    if let Some(mut t) = terminal {
        let _ = t.killer.kill();
        let _ = t.exited.recv_timeout(Duration::from_secs(5));
    }
}

pub fn kill_all(app: &AppHandle) {
    for t in app.state::<Terminals>().0.lock().unwrap().values_mut() {
        let _ = t.killer.kill();
    }
}
