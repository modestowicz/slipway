//! Slipway desktop app: a thin layer of Tauri commands over `slipway-core`.

// No console window next to the app on Windows release builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::collections::{BTreeMap, HashMap};
use std::fs;
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, mpsc};
use std::thread;
use std::time::Duration;

use portable_pty::{ChildKiller, CommandBuilder, MasterPty, PtySize, native_pty_system};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use slipway_core::{
    DEFAULT_INSTRUCTIONS, Feature, Project, Watcher, add_instructions, check_instructions, meta_text, replace_instructions, scan,
    scan_project, valid_name, write_atomic,
};
use tauri::ipc::{Channel, InvokeResponseBody};
use tauri::{AppHandle, Emitter, Manager, RunEvent};

#[derive(Default, Serialize, Deserialize)]
struct Config {
    #[serde(skip_serializing_if = "Option::is_none")]
    repo_dir: Option<PathBuf>,
    /// Project name to the command its terminal runs.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    terminal_commands: BTreeMap<String, String>,
    /// The `CLAUDE.md` backlog instructions, when they differ from the default.
    #[serde(skip_serializing_if = "Option::is_none")]
    instructions: Option<String>,
}

fn config_path(app: &AppHandle) -> Result<PathBuf, String> {
    Ok(app.path().app_config_dir().map_err(|e| e.to_string())?.join("config.json"))
}

/// Read on every call, so a hand edit of the config file applies without a restart.
fn read_config(app: &AppHandle) -> Result<Config, String> {
    let path = config_path(app)?;
    match fs::read(&path) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(Config::default()),
        Err(e) => Err(format!("{}: {e}", path.display())),
        Ok(bytes) => serde_json::from_slice(&bytes).map_err(|e| format!("{}: {e}", path.display())),
    }
}

fn write_config(app: &AppHandle, config: &Config) -> Result<(), String> {
    let json = serde_json::to_vec_pretty(config).map_err(|e| e.to_string())?;
    let file = config_path(app)?;
    fs::create_dir_all(file.parent().unwrap()).map_err(|e| e.to_string())?;
    write_atomic(&file, &json).map_err(|e| e.to_string())
}

/// The watcher on the repos folder it watches.
#[derive(Default)]
struct Watching(Mutex<Option<(PathBuf, Watcher)>>);

/// Watches `dir`, replacing a watcher on another folder. Called whenever the config is read, so the
/// watcher follows hand edits too. A failed watch is retried on the next call.
fn watch(app: &AppHandle, dir: &Path) {
    let state = app.state::<Watching>();
    let mut watching = state.0.lock().unwrap();
    if watching.as_ref().is_some_and(|(d, _)| d == dir) {
        return;
    }
    *watching = None;
    let handle = app.clone();
    match slipway_core::watch(dir, move |project| {
        let _ = handle.emit("change", json!({ "project": project }));
    }) {
        Ok(w) => *watching = Some((dir.to_path_buf(), w)),
        Err(e) => eprintln!("watching {}: {e}", dir.display()),
    }
}

fn instructions(app: &AppHandle) -> Result<String, String> {
    Ok(read_config(app)?.instructions.unwrap_or_else(|| DEFAULT_INSTRUCTIONS.to_string()))
}

fn repo_dir(app: &AppHandle) -> Result<PathBuf, String> {
    let dir = read_config(app)?.repo_dir.ok_or_else(|| "no repos folder set".to_string())?;
    watch(app, &dir);
    Ok(dir)
}

fn project(app: &AppHandle, name: &str) -> Result<Project, String> {
    if !valid_name(name) {
        return Err(format!("invalid project name: {name}"));
    }
    scan_project(&repo_dir(app)?, name).map_err(|e| e.to_string())?.ok_or_else(|| format!("project not found: {name}"))
}

#[tauri::command(async)]
fn get_repo_dir(app: AppHandle) -> Result<Option<PathBuf>, String> {
    let dir = read_config(&app)?.repo_dir;
    if let Some(dir) = &dir {
        watch(&app, dir);
    }
    Ok(dir)
}

#[tauri::command(async)]
fn set_repo_dir(app: AppHandle, path: PathBuf) -> Result<(), String> {
    if !path.is_absolute() || !path.is_dir() {
        return Err(format!("not an absolute path to a folder: {}", path.display()));
    }
    // A broken config file is replaced, so picking a folder always recovers.
    let mut config = read_config(&app).unwrap_or_default();
    config.repo_dir = Some(path.clone());
    write_config(&app, &config)?;
    watch(&app, &path);
    Ok(())
}

#[tauri::command(async)]
fn list_projects(app: AppHandle) -> Result<Vec<Value>, String> {
    let projects = scan(&repo_dir(&app)?).map_err(|e| e.to_string())?;
    let mut commands = read_config(&app)?.terminal_commands;
    Ok(projects
        .into_iter()
        .map(|p| {
            let mut v = json!({"name": p.name, "description": p.description});
            if let Some(c) = commands.remove(&p.name) {
                v["terminal_command"] = c.into();
            }
            v
        })
        .collect())
}

#[tauri::command(async)]
fn set_terminal_command(app: AppHandle, project: String, command: String) -> Result<(), String> {
    if !valid_name(&project) {
        return Err(format!("invalid project name: {project}"));
    }
    let mut config = read_config(&app)?;
    match command.trim() {
        "" => config.terminal_commands.remove(&project),
        c => config.terminal_commands.insert(project, c.to_string()),
    };
    write_config(&app, &config)
}

/// A process in a PTY, one per feature.
struct Terminal {
    /// Tells this process's `terminal_exit` from a later process's in the same feature.
    id: u64,
    master: Box<dyn MasterPty + Send>,
    /// Own lock: a write blocks while the PTY's input buffer is full, which must not block other terminals.
    writer: Arc<Mutex<Box<dyn Write + Send>>>,
    killer: Box<dyn ChildKiller + Send + Sync>,
    /// Swapped when the UI reattaches, for example after a webview reload.
    output: Arc<Mutex<Channel>>,
    /// Receives once the process has exited.
    exited: mpsc::Receiver<()>,
}

/// Running terminals by `(project, feature)`.
#[derive(Default)]
struct Terminals(Mutex<HashMap<(String, String), Terminal>>);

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

#[tauri::command(async)]
fn terminal_open(
    app: AppHandle,
    project: String,
    feature: String,
    cols: u16,
    rows: u16,
    on_data: Channel,
) -> Result<u64, String> {
    let state = app.state::<Terminals>();
    let mut terminals = state.0.lock().unwrap();
    let key = (project, feature);
    if let Some(t) = terminals.get(&key) {
        *t.output.lock().unwrap() = on_data;
        // The reattaching UI may have another size than the one the PTY has.
        t.master.resize(pty_size(cols, rows)).map_err(|e| e.to_string())?;
        return Ok(t.id);
    }
    let (project, feature) = &key;
    let command = read_config(&app)?
        .terminal_commands
        .remove(project)
        .ok_or_else(|| format!("no terminal command for {project}"))?;
    let path = get_feature(app.clone(), project.clone(), feature.clone())?.path;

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
    let output = Arc::new(Mutex::new(on_data));

    let out = output.clone();
    let reading = thread::spawn(move || {
        let mut buf = [0; 8192];
        // Raw bytes: the UI decodes them, so a character split across reads stays intact.
        while let Ok(n @ 1..) = reader.read(&mut buf) {
            let _ = out.lock().unwrap().send(InvokeResponseBody::Raw(buf[..n].to_vec()));
        }
    });
    let handle = app.clone();
    let k = key.clone();
    let out = output.clone();
    let (exit_tx, exited) = mpsc::channel();
    thread::spawn(move || {
        let code = child.wait().map_or(1, |s| s.exit_code());
        let _ = exit_tx.send(());
        // Dropping the master ends the reader on Windows (ConPTY); on Unix it drains what is left first.
        handle.state::<Terminals>().0.lock().unwrap().remove(&k);
        let _ = reading.join();
        // Through the output channel, not the event, so it shows after the last output.
        let note = format!("\r\n[process exited with code {code}]\r\n");
        let _ = out.lock().unwrap().send(InvokeResponseBody::Raw(note.into_bytes()));
        let _ = handle.emit("terminal_exit", json!({"project": k.0, "feature": k.1, "id": id, "code": code}));
    });

    // The waiter's remove blocks on this lock until the insert is done.
    terminals.insert(key, Terminal { id, master: pair.master, writer, killer, output, exited });
    Ok(id)
}

#[tauri::command(async)]
fn list_features(app: AppHandle, project: String) -> Result<Vec<Value>, String> {
    let features = self::project(&app, &project)?.features;
    Ok(features
        .into_iter()
        .map(|f| {
            let mut v = json!({"name": f.name, "title": f.title, "description": f.description, "path": f.path});
            if let Some(e) = f.error {
                v["error"] = e.into();
            }
            v
        })
        .collect())
}

#[tauri::command(async)]
fn get_feature(app: AppHandle, project: String, feature: String) -> Result<Feature, String> {
    self::project(&app, &project)?
        .features
        .into_iter()
        .find(|f| f.name == feature)
        .ok_or_else(|| format!("feature not found: {feature}"))
}

#[tauri::command(async)]
fn set_feature_description(app: AppHandle, project: String, feature: String, description: String) -> Result<(), String> {
    if description.trim().is_empty() {
        return Err("a feature needs a description".to_string());
    }
    let f = get_feature(app.clone(), project, feature.clone())?;
    let path = f.path;
    write_atomic(&path.join("backlog").join(&feature).join("meta.md"), meta_text(&f.title, &description).as_bytes())
        .map_err(|e| e.to_string())?;
    // The description is saved by now, so a failure here must not report the save as failed.
    if let Err(e) = instructions(&app).and_then(|text| add_instructions(&path, &text)) {
        eprintln!("adding instructions: {e}");
    }
    Ok(())
}

#[tauri::command(async)]
fn get_archive(app: AppHandle, project: String) -> Result<Value, String> {
    let mut archive = serde_json::to_value(self::project(&app, &project)?.archive).unwrap();
    // Merged features are done as a whole: their phase statuses are not shown.
    for feature in archive.as_array_mut().unwrap() {
        for phase in feature["phases"].as_array_mut().unwrap() {
            phase.as_object_mut().unwrap().remove("status");
        }
    }
    Ok(archive)
}

#[tauri::command(async)]
fn terminal_write(app: AppHandle, project: String, feature: String, data: Vec<u8>) -> Result<(), String> {
    let state = app.state::<Terminals>();
    let writer = state.0.lock().unwrap().get(&(project, feature)).ok_or("terminal not running")?.writer.clone();
    let mut writer = writer.lock().unwrap();
    writer.write_all(&data).and_then(|()| writer.flush()).map_err(|e| e.to_string())
}

#[tauri::command(async)]
fn terminal_resize(app: AppHandle, project: String, feature: String, cols: u16, rows: u16) -> Result<(), String> {
    let state = app.state::<Terminals>();
    let terminals = state.0.lock().unwrap();
    let t = terminals.get(&(project, feature)).ok_or("terminal not running")?;
    t.master.resize(pty_size(cols, rows)).map_err(|e| e.to_string())
}

#[tauri::command(async)]
fn create_project(app: AppHandle, name: String, description: String) -> Result<PathBuf, String> {
    slipway_core::create_project(&repo_dir(&app)?, &name, &description)
}

#[tauri::command(async)]
fn create_feature(app: AppHandle, project: String, name: String, title: String, description: String) -> Result<PathBuf, String> {
    slipway_core::create_feature(&repo_dir(&app)?, &project, &name, &title, &description, &instructions(&app)?)
}

#[tauri::command(async)]
fn get_instructions(app: AppHandle) -> Result<String, String> {
    instructions(&app)
}

/// Saves the instructions for new blocks and, with `apply`, replaces the block in every open feature of every project.
#[tauri::command(async)]
fn set_instructions(app: AppHandle, text: String, apply: bool) -> Result<Value, String> {
    check_instructions(&text)?;
    let mut config = read_config(&app)?;
    // Default text is not stored, so a later default reaches it.
    config.instructions = (text.trim_end() != DEFAULT_INSTRUCTIONS.trim_end()).then(|| text.clone());
    write_config(&app, &config)?;
    let (mut updated, mut errors) = (0, Vec::new());
    if apply {
        let projects = repo_dir(&app).and_then(|dir| scan(&dir).map_err(|e| e.to_string()));
        for project in projects.map_err(|e| format!("Saved, but the features could not be listed: {e}"))? {
            for feature in project.features {
                match replace_instructions(&feature.path, &text) {
                    Ok(()) => updated += 1,
                    Err(e) => errors.push(format!("{}/{}: {e}", project.name, feature.name)),
                }
            }
        }
    }
    Ok(json!({"updated": updated, "errors": errors}))
}

#[tauri::command(async)]
fn merge_feature(app: AppHandle, project: String, feature: String) -> Result<(), String> {
    let repos = repo_dir(&app)?;
    slipway_core::merge_feature(&repos, &project, &feature)?;
    // The terminal's process has the worktree as its working folder.
    let terminal = app.state::<Terminals>().0.lock().unwrap().remove(&(project.clone(), feature.clone()));
    if let Some(mut t) = terminal {
        let _ = t.killer.kill();
        // A process still exiting may write to the worktree or hold it open, which fails the remove.
        let _ = t.exited.recv_timeout(Duration::from_secs(5));
    }
    slipway_core::remove_feature(&repos, &project, &feature)
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_window_state::Builder::default().build())
        .manage(Watching::default())
        .manage(Terminals::default())
        .invoke_handler(tauri::generate_handler![
            get_repo_dir,
            set_repo_dir,
            list_projects,
            set_terminal_command,
            terminal_open,
            terminal_write,
            terminal_resize,
            create_project,
            list_features,
            create_feature,
            get_feature,
            set_feature_description,
            get_archive,
            get_instructions,
            set_instructions,
            merge_feature
        ])
        .build(tauri::generate_context!())
        .expect("error while running Slipway")
        .run(|app, event| {
            if let RunEvent::Exit = event {
                for t in app.state::<Terminals>().0.lock().unwrap().values_mut() {
                    let _ = t.killer.kill();
                }
            }
        });
}
