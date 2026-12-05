use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::{Feature, Status, add_agents, add_instructions, meta_text, scan_project, valid_name, write_atomic};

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

/// Runs git without a shell, so the user's git config applies. Returns the trimmed stdout; the error is git's stderr and stdout.
fn git(dir: &Path, args: &[&str]) -> Result<String, String> {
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
        // A merge conflict is reported on stdout.
        let err: Vec<String> = [&out.stderr, &out.stdout]
            .map(|b| String::from_utf8_lossy(b).trim().to_string())
            .into_iter()
            .filter(|s| !s.is_empty())
            .collect();
        return Err(if err.is_empty() { format!("git {} failed", args.join(" ")) } else { err.join("\n") });
    }
    Ok(String::from_utf8_lossy(&out.stdout).trim().to_string())
}

/// The time (Unix seconds) of the latest commit that touched each `backlog/<feature>/` folder in the main worktree `root`.
pub fn archive_dates(root: &Path) -> Result<HashMap<String, u64>, String> {
    let log = git(root, &["-c", "core.quotePath=false", "log", "--format=@%ct", "--name-only", "--", "backlog"])?;
    let mut dates = HashMap::new();
    let mut time = 0;
    for line in log.lines() {
        if let Some(t) = line.strip_prefix('@') {
            time = t.parse().unwrap_or(0);
        } else if let Some((feature, _)) = line.strip_prefix("backlog/").and_then(|rest| rest.split_once('/')) {
            let date = dates.entry(feature.to_string()).or_insert(0);
            *date = time.max(*date);
        }
    }
    Ok(dates)
}

/// Newest date first, features without a date after them, ties by name.
pub fn sort_archive(archive: &mut [Feature], dates: &HashMap<String, u64>) {
    archive.sort_by(|a, b| dates.get(&b.name).cmp(&dates.get(&a.name)).then_with(|| a.name.cmp(&b.name)));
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
        git(&root, &["commit", "-q", "--allow-empty", "-m", &format!("Initialize {name}")]).map(drop)
    })();
    if let Err(e) = result {
        let _ = fs::remove_dir_all(&root);
        return Err(e);
    }
    Ok(root)
}

/// `git worktree add -b <name> <repos>/<project>-<name> main` and `backlog/<name>/meta.md` with `title` and `description`, the `instructions` in `CLAUDE.md`, and the missing `AGENTS` in `.claude/agents/`. Git refuses an existing branch.
pub fn create_feature(
    repos: &Path,
    project: &str,
    name: &str,
    title: &str,
    description: &str,
    instructions: &str,
) -> Result<PathBuf, String> {
    let root = project_root(repos, project, name)?;
    let title = title.trim();
    if title.is_empty() || title.chars().count() > 100 || title.chars().any(|c| c.is_control() || matches!(c, '\u{2028}' | '\u{2029}')) {
        return Err("feature name must be one line of at most 100 characters".to_string());
    }
    if description.trim().is_empty() {
        return Err("a feature needs a description".to_string());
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
    write_atomic(&dir.join("meta.md"), meta_text(title, description).as_bytes()).map_err(|e| e.to_string())?;
    // The feature exists by now, so a failure here must not report it as not created. The next description save retries.
    if let Err(e) = add_instructions(&worktree, instructions) {
        eprintln!("adding instructions: {e}");
    }
    if let Err(e) = add_agents(&worktree) {
        eprintln!("adding agents: {e}");
    }
    Ok(worktree)
}

/// `<repos>/<project>` after checking both names and that the project exists.
fn project_root(repos: &Path, project: &str, name: &str) -> Result<PathBuf, String> {
    if !valid_name(project) {
        return Err(format!("invalid project name: {project}"));
    }
    if !valid_name(name) {
        return Err(format!("invalid feature name: {name}"));
    }
    let root = repos.join(project);
    if !root.join(".git").is_dir() || !root.join("backlog").join("meta.md").is_file() {
        return Err(format!("project not found: {project}"));
    }
    Ok(root)
}

/// `git -C <repos>/<project> merge --squash <name>` and `git commit -m <title>`, once every phase is `done` and both
/// worktrees are clean. A failed squash or commit is reset, so main stays on its old commit.
pub fn merge_feature(repos: &Path, project: &str, name: &str) -> Result<(), String> {
    let root = project_root(repos, project, name)?;
    let p = scan_project(repos, project)
        .map_err(|e| e.to_string())?
        .ok_or_else(|| format!("project not found: {project}"))?;
    if p.archive.iter().any(|f| f.name == name) {
        return Err(format!("feature already merged: {name}"));
    }
    let f = p.features.iter().find(|f| f.name == name).ok_or_else(|| format!("feature not found: {name}"))?;
    if let Some(e) = &f.error {
        return Err(e.clone());
    }
    if f.phases.is_empty() {
        return Err("the feature has no phases".to_string());
    }
    if let Some(ph) = f.phases.iter().find(|ph| ph.error.is_some() || ph.status != Status::Done) {
        return Err(format!("phase not done: {}", ph.file));
    }
    // A detached HEAD fails symbolic-ref: also not on main.
    if git(&root, &["symbolic-ref", "--short", "HEAD"]).unwrap_or_default() != "main" {
        return Err(format!("{} is not on main", root.display()));
    }
    if !git(&root, &["status", "--porcelain", "--untracked-files=no"])?.is_empty() {
        return Err(format!("{} has uncommitted changes", root.display()));
    }
    // The reset below must not throw away a merge, cherry-pick or revert the user has in progress.
    for head in ["MERGE_HEAD", "CHERRY_PICK_HEAD", "REVERT_HEAD"] {
        if git(&root, &["rev-parse", "-q", "--verify", head]).is_ok() {
            return Err(format!("{} has a merge, cherry-pick or revert in progress", root.display()));
        }
    }
    // The checks above read this worktree, so it must hold the branch that is merged.
    if git(&f.path, &["symbolic-ref", "--short", "HEAD"]).unwrap_or_default() != name {
        return Err(format!("{} is not on {name}", f.path.display()));
    }
    if !git(&f.path, &["status", "--porcelain", "--untracked-files=all"])?.is_empty() {
        return Err(format!("{} has uncommitted changes", f.path.display()));
    }
    // `--ff` overrides `merge.ff=false`, which git refuses with `--squash`. `--cleanup=verbatim` keeps a title
    // starting with `#` under `commit.cleanup=strip`. `--squash` sets no MERGE_HEAD, so `merge --abort` cannot undo it; `reset --merge` drops what it staged.
    git(&root, &["merge", "-q", "--squash", "--ff", name])
        .and_then(|_| git(&root, &["commit", "-q", "--cleanup=verbatim", "-m", &f.title]))
        .map(drop)
        .inspect_err(|_| {
            let _ = git(&root, &["reset", "-q", "--merge"]);
        })
}

/// `git worktree remove [--force] <repos>/<project>-<name>`, then `git branch -D <name>`. Called after `merge_feature`
/// with `force = false`, and by Remove with `force = true`, which discards uncommitted and untracked changes.
/// `-D`, because a squash-merged branch is never an ancestor of `main`. The caller prefixes the error with what it did.
pub fn remove_feature(repos: &Path, project: &str, name: &str, force: bool) -> Result<(), String> {
    let root = project_root(repos, project, name)?;
    let worktree = repos.join(format!("{project}-{name}"));
    let path = worktree.to_str().ok_or("repos folder path is not UTF-8")?;
    let args: &[&str] = if force { &["worktree", "remove", "--force", path] } else { &["worktree", "remove", path] };
    git(&root, args).map_err(|e| {
        let hint = args[..args.len() - 1].join(" ");
        format!("the worktree was not removed: {e}\nRemove it with git {hint}, then delete the branch with git branch -D {name}.")
    })?;
    git(&root, &["branch", "-D", name])
        .map(drop)
        .map_err(|e| format!("the branch was not deleted: {e}\nDelete it with git branch -D {name}."))
}
