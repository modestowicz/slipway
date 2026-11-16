use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::thread;
use std::time::{Duration, Instant};

use notify::event::ModifyKind;
use notify::{Event, EventKind, RecommendedWatcher, RecursiveMode, Watcher as _};

use crate::scan::{list_dirs, worktree_project};

/// Quiet time before a batch of events is reported.
const DEBOUNCE: Duration = Duration::from_millis(150);
/// Longest wait for quiet, so steady writes somewhere do not hold back a batch forever.
const MAX_WAIT: Duration = Duration::from_secs(1);

/// A running watch on a repos folder; it stops when dropped.
pub struct Watcher {
    /// `None` stops the watch thread.
    tx: mpsc::Sender<Option<notify::Result<Event>>>,
}

impl Drop for Watcher {
    fn drop(&mut self) {
        let _ = self.tx.send(None);
    }
}

/// A watched path and whether it is watched recursively.
type Target = (PathBuf, bool);

/// Watches the repos folder for new folders, `backlog/` of each folder in it recursively, and folders
/// without `backlog/` yet non-recursively, so a new one is picked up. Whole worktrees are never watched.
/// About 150 ms after changes settle, calls `on_change` once per affected project.
pub fn watch(repos: &Path, mut on_change: impl FnMut(&str) + Send + 'static) -> notify::Result<Watcher> {
    let (tx, rx) = mpsc::channel();
    let events = tx.clone();
    let mut watcher = notify::recommended_watcher(move |r| {
        let _ = events.send(Some(r));
    })?;
    // FSEvents reports real paths, so a repos folder behind a symlink would match no event path.
    let repos = repos.canonicalize()?;
    watcher.watch(&repos, RecursiveMode::NonRecursive)?;
    let mut watched = BTreeSet::new();
    update(&mut watcher, &list_dirs(&repos).unwrap_or_default(), &mut watched, &[]);

    thread::spawn(move || {
        loop {
            let mut paths = Vec::new();
            let mut lost = false;
            let mut deadline: Option<(Instant, Instant)> = None; // (end of quiet time, end of max wait)
            loop {
                let msg = match deadline {
                    None => rx.recv().ok(),
                    Some((quiet, max)) => {
                        match rx.recv_timeout(quiet.min(max).saturating_duration_since(Instant::now())) {
                            Err(RecvTimeoutError::Timeout) => break,
                            r => r.ok(),
                        }
                    }
                };
                match msg {
                    None | Some(None) => return,
                    // Reads are events too (inotify reports opens): skipping them keeps the rescan that
                    // follows a change from triggering another change.
                    Some(Some(Ok(e)))
                        if matches!(e.kind, EventKind::Access(_) | EventKind::Modify(ModifyKind::Metadata(_))) =>
                    {
                        continue;
                    }
                    Some(Some(Ok(e))) => {
                        lost |= e.need_rescan();
                        paths.extend(e.paths);
                    }
                    // Events may be lost (for example a queue overflow).
                    Some(Some(Err(_))) => lost = true,
                }
                let now = Instant::now();
                deadline = Some((now + DEBOUNCE, deadline.map_or(now + MAX_WAIT, |(_, max)| max)));
            }
            let folders = list_dirs(&repos).unwrap_or_default();
            if lost {
                paths.extend(folders.iter().map(|(_, p)| p.clone()));
            }
            update(&mut watcher, &folders, &mut watched, &paths);
            for project in affected(&repos, &folders, &paths) {
                on_change(&project);
            }
        }
    });
    Ok(Watcher { tx })
}

/// Watches the targets the folders need now, and stops watching the ones they no longer need.
fn update(
    watcher: &mut RecommendedWatcher,
    folders: &[(String, PathBuf)],
    watched: &mut BTreeSet<Target>,
    changed: &[PathBuf],
) {
    let mut want = BTreeSet::new();
    for (_, dir) in folders {
        let backlog = dir.join("backlog");
        want.insert(if backlog.is_dir() { (backlog, true) } else { (dir.clone(), false) });
    }
    for target in watched.clone() {
        // A target that changed itself may have been removed and created again: watch it anew.
        if !want.contains(&target) || changed.contains(&target.0) {
            let _ = watcher.unwatch(&target.0);
            watched.remove(&target);
        }
    }
    for target in want {
        let mode = if target.1 { RecursiveMode::Recursive } else { RecursiveMode::NonRecursive };
        if !watched.contains(&target) && watcher.watch(&target.0, mode).is_ok() {
            watched.insert(target);
        }
    }
}

/// The projects the changed paths belong to: by the worktree's `gitdir:`, else by the longest project
/// name that the folder name is or starts with `<Project>-` (a removed worktree has no `.git` left).
fn affected(repos: &Path, folders: &[(String, PathBuf)], paths: &[PathBuf]) -> BTreeSet<String> {
    let projects: Vec<&str> =
        folders.iter().filter(|(_, p)| p.join(".git").is_dir()).map(|(n, _)| n.as_str()).collect();
    let mut affected = BTreeSet::new();
    for path in paths {
        let Some(folder) = path.strip_prefix(repos).ok().and_then(|r| r.iter().next()).and_then(|f| f.to_str()) else {
            continue;
        };
        let project = worktree_project(&repos.join(folder)).or_else(|| {
            projects
                .iter()
                .filter(|p| folder == **p || folder.strip_prefix(**p).is_some_and(|r| r.starts_with('-')))
                .max_by_key(|p| p.len())
                .map(|p| p.to_string())
        });
        affected.extend(project);
    }
    affected
}
