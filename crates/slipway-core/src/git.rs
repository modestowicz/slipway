use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::{add_instructions, valid_name, write_atomic};

/// The `git` binary. An app started from Finder, the Dock or the Start menu does not get the shell's `PATH`,
/// so the usual install folders are tried after it.
pub fn find_git() -> Option<PathBuf> {
    let exe = if cfg!(windows) { "git.exe" } else { "git" };
    let path = std::env::var_os("PATH").unwrap_or_default();
    let fallback: &[&str] = if cfg!(windows) { &[] } else { &["/opt/homebrew/bin", "/usr/local/bin", "/usr/bin"] };
    std::env::split_paths(&path)
        .chain(fallback.iter().map(PathBuf::from))
        .map(|dir| dir.join(exe))
        .find(|p| p.is_file())
}

/// Runs git without a shell, so the user's git config applies. The error is git's stderr.
fn git(dir: &Path, args: &[&str]) -> Result<(), String> {
    let bin = find_git().ok_or("git not found in PATH, /opt/homebrew/bin, /usr/local/bin or /usr/bin")?;
    let mut cmd = Command::new(bin);
    cmd.arg("-C").arg(dir).args(args);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    }
    let out = cmd.output().map_err(|e| format!("git: {e}"))?;
    if !out.status.success() {
        let err = String::from_utf8_lossy(&out.stderr).trim().to_string();
        return Err(if err.is_empty() { format!("git {} failed", args.join(" ")) } else { err });
    }
    Ok(())
}

/// `git init -b main <repos>/<name>`, `backlog/meta.md` and the empty initial commit.
/// On failure the new folder is removed, so the create can be retried.
pub fn create_project(repos: &Path, name: &str, description: &str) -> Result<PathBuf, String> {
    if !valid_name(name) {
        return Err(format!("invalid project name: {name}"));
    }
    let root = repos.join(name);
    // Creating the folder here, not in git init, makes sure the cleanup below only removes a folder this call made.
    fs::create_dir(&root).map_err(|e| match e.kind() {
        std::io::ErrorKind::AlreadyExists => format!("folder exists: {}", root.display()),
        _ => e.to_string(),
    })?;
    let result = (|| {
        git(repos, &["init", "-q", "-b", "main", name])?;
        let backlog = root.join("backlog");
        fs::create_dir(&backlog).map_err(|e| e.to_string())?;
        write_atomic(&backlog.join("meta.md"), description.as_bytes()).map_err(|e| e.to_string())?;
        git(&root, &["commit", "-q", "--allow-empty", "-m", &format!("Initialize {name}")])
    })();
    if let Err(e) = result {
        let _ = fs::remove_dir_all(&root);
        return Err(e);
    }
    Ok(root)
}

/// `git worktree add -b <name> <repos>/<project>-<name> main` and `backlog/<name>/meta.md`, and the `instructions` in `CLAUDE.md`. Git refuses an existing branch.
pub fn create_feature(repos: &Path, project: &str, name: &str, description: &str, instructions: &str) -> Result<PathBuf, String> {
    if !valid_name(project) {
        return Err(format!("invalid project name: {project}"));
    }
    if !valid_name(name) {
        return Err(format!("invalid feature name: {name}"));
    }
    if description.trim().is_empty() {
        return Err("a feature needs a description".to_string());
    }
    let root = repos.join(project);
    if !root.join(".git").is_dir() || !root.join("backlog").join("meta.md").is_file() {
        return Err(format!("project not found: {project}"));
    }
    if root.join("backlog").join(name).exists() {
        return Err(format!("feature already merged: {name}"));
    }
    let worktree = repos.join(format!("{project}-{name}"));
    if worktree.exists() {
        return Err(format!("folder exists: {}", worktree.display()));
    }
    let path = worktree.to_str().ok_or("repos folder path is not UTF-8")?;
    git(&root, &["worktree", "add", "-q", "-b", name, path, "main"])?;
    let dir = worktree.join("backlog").join(name);
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    write_atomic(&dir.join("meta.md"), description.as_bytes()).map_err(|e| e.to_string())?;
    // The feature exists by now, so a failure here must not report it as not created. The next description save retries.
    if let Err(e) = add_instructions(&worktree, instructions) {
        eprintln!("adding instructions: {e}");
    }
    Ok(worktree)
}
