use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use notify::{RecommendedWatcher, RecursiveMode};
use notify_debouncer_mini::{DebounceEventResult, Debouncer, new_debouncer};

use crate::scan::{list_dirs, worktree_project};

/// A running watch on a repos folder; it stops when dropped.
pub struct Watcher {
    /// `None` stops the watch thread.
    tx: mpsc::Sender<Option<DebounceEventResult>>,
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
    let mut debouncer = new_debouncer(Duration::from_millis(150), move |r| {
        let _ = events.send(Some(r));
    })?;
    debouncer.watcher().watch(repos, RecursiveMode::NonRecursive)?;
    let repos = repos.to_path_buf();
    let mut watched = BTreeSet::new();
    update(&mut debouncer, &repos, &mut watched, &[]);

    thread::spawn(move || {
        while let Ok(Some(result)) = rx.recv() {
            let folders = list_dirs(&repos).unwrap_or_default();
            let paths: Vec<PathBuf> = match result {
                Ok(events) => events.into_iter().map(|e| e.path).collect(),
                // Events may be lost (for example a queue overflow): treat every folder as changed.
                Err(_) => folders.iter().map(|(_, p)| p.clone()).collect(),
            };
            update(&mut debouncer, &repos, &mut watched, &paths);
            for project in affected(&repos, &folders, &paths) {
                on_change(&project);
            }
        }
    });
    Ok(Watcher { tx })
}

/// Watches the targets the folders need now, and stops watching the ones they no longer need.
fn update(
    debouncer: &mut Debouncer<RecommendedWatcher>,
    repos: &Path,
    watched: &mut BTreeSet<Target>,
    changed: &[PathBuf],
) {
    let mut want = BTreeSet::new();
    for (_, dir) in list_dirs(repos).unwrap_or_default() {
        let backlog = dir.join("backlog");
        want.insert(if backlog.is_dir() { (backlog, true) } else { (dir, false) });
    }
    let watcher = debouncer.watcher();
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
