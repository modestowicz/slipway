use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::{
    Feature, Status, add_instructions, meta_text, replace_instructions, scan_project, valid_name, write_atomic,
};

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

/// A new folder: `git init -b main <repos>/<name>` and a first commit `Initialize <name>` with `backlog/meta.md`.
/// An existing folder is adopted, see `adopt`. On failure the new folder is removed, so the create can be retried.
pub fn create_project(repos: &Path, name: &str, description: &str) -> Result<PathBuf, String> {
    if !valid_name(name) {
        return Err(format!("invalid project name: {name}"));
    }
    let root = repos.join(name);
    // Creating the folder here, not in git init, makes sure the cleanup below only removes a folder this call made.
    match fs::create_dir(&root) {
        Ok(()) => {}
        Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {
            return adopt(&root, name, description).map(|()| root);
        }
        Err(e) => return Err(e.to_string()),
    }
    init_project(repos, &root, name, description)
}

/// Like `create_project`, but refuses a folder that exists instead of adopting it, so a caller's cleanup of the
/// returned folder never removes a repository it did not make.
pub(crate) fn create_new_project(repos: &Path, name: &str, description: &str) -> Result<PathBuf, String> {
    if !valid_name(name) {
        return Err(format!("invalid project name: {name}"));
    }
    let root = repos.join(name);
    match fs::create_dir(&root) {
        Ok(()) => init_project(repos, &root, name, description),
        Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => Err(format!("folder exists: {}", root.display())),
        Err(e) => Err(e.to_string()),
    }
}

/// Initializes the folder `root` that the caller has just created; removes it on failure.
fn init_project(repos: &Path, root: &Path, name: &str, description: &str) -> Result<PathBuf, String> {
    let root = root.to_path_buf();
    let result = (|| {
        git(repos, &["init", "-q", "-b", "main", name])?;
        let backlog = root.join("backlog");
        fs::create_dir(&backlog).map_err(|e| e.to_string())?;
        write_atomic(&backlog.join("meta.md"), description.as_bytes()).map_err(|e| e.to_string())?;
        git(&root, &["add", "--", "backlog/meta.md"])?;
        git(&root, &["commit", "-q", "-m", &format!("Initialize {name}")]).map(drop)
    })();
    if let Err(e) = result {
        let _ = fs::remove_dir_all(&root);
        return Err(e);
    }
    Ok(root)
}

/// Writes `backlog/meta.md` in the existing folder `root` and commits only it as `Add Slipway backlog`.
/// Only a git repository (`.git` folder) on `main` with a clean status is adopted, so no user file is ever committed;
/// anything else is refused with nothing changed. On failure only what this call made is removed.
fn adopt(root: &Path, name: &str, description: &str) -> Result<(), String> {
    let is_dir = |p: &Path| fs::symlink_metadata(p).is_ok_and(|m| m.is_dir());
    let path = root.display();
    if fs::symlink_metadata(root).is_ok_and(|m| m.is_symlink()) {
        return Err(format!("{path} is a symlink: add the folder it points to under its own name"));
    }
    if !is_dir(root) {
        return Err(format!("folder exists: {path}"));
    }
    let dot_git = root.join(".git");
    let backlog = root.join("backlog");
    let meta = backlog.join("meta.md");
    if is_dir(&dot_git) && meta.is_file() {
        return Err(format!("project exists: {name}"));
    }
    match fs::symlink_metadata(&dot_git) {
        Err(_) => return Err(format!("{path} is not a git repository: run git init -b main and commit first")),
        Ok(m) if !m.is_dir() => return Err(format!("{path} is a git worktree or submodule, not a repository")),
        Ok(_) => {}
    }
    // An empty or broken `.git` makes git use a parent repository. This also surfaces git's own errors (git missing, safe.directory).
    let top = git(root, &["rev-parse", "--show-toplevel"])?;
    if !matches!((fs::canonicalize(&top), fs::canonicalize(root)), (Ok(a), Ok(b)) if a == b) {
        return Err(format!("{path} is not a git repository: run git init -b main and commit first"));
    }
    // After the check above, this fails only on a detached HEAD.
    let branch = git(root, &["symbolic-ref", "--short", "-q", "HEAD"]).unwrap_or_default();
    if branch != "main" {
        let not = if branch.is_empty() { String::new() } else { format!(", not {branch}") };
        return Err(format!("the repository must be on branch main{not}"));
    }
    if ["MERGE_HEAD", "CHERRY_PICK_HEAD", "REVERT_HEAD", "rebase-merge", "rebase-apply"]
        .iter()
        .any(|f| dot_git.join(f).exists())
    {
        return Err("the repository has a merge, cherry-pick, revert or rebase in progress".to_string());
    }
    // `--untracked-files=all` overrides a `status.showUntrackedFiles=no` config.
    if !git(root, &["status", "--porcelain", "--untracked-files=all"])?.is_empty() {
        return Err("the repository has uncommitted or untracked changes".to_string());
    }
    // A tracked symlink here would make the write or the rollback touch files outside this call's own.
    if fs::symlink_metadata(&meta).is_ok() || fs::symlink_metadata(&backlog).is_ok_and(|m| !m.is_dir()) {
        return Err(format!("{path} has a backlog/meta.md or a backlog that is not a folder"));
    }
    let new_backlog = !backlog.exists();
    let result = (|| {
        if new_backlog {
            fs::create_dir(&backlog).map_err(|e| e.to_string())?;
        }
        write_atomic(&meta, description.as_bytes()).map_err(|e| e.to_string())?;
        git(root, &["add", "--", "backlog/meta.md"])?;
        git(root, &["commit", "-q", "-m", "Add Slipway backlog"]).map(drop)
    })();
    if let Err(e) = result {
        let _ = git(root, &["rm", "--cached", "-q", "--ignore-unmatch", "--", "backlog/meta.md"]);
        let _ = fs::remove_file(&meta);
        if new_backlog {
            let _ = fs::remove_dir(&backlog);
        }
        return Err(e);
    }
    Ok(())
}

/// `git worktree add -b <name> <repos>/<project>-<name> main` and `backlog/<name>/meta.md` with `title` and `description`, and the `INSTRUCTIONS` in `AGENTS.md`, imported by an existing `CLAUDE.md`, committed by `add_workflow`. Git refuses an existing branch.
pub fn create_feature(
    repos: &Path,
    project: &str,
    name: &str,
    title: &str,
    description: &str,
) -> Result<PathBuf, String> {
    let root = project_root(repos, project, name)?;
    check_title(title)?;
    let title = title.trim();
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
    if let Err(e) = add_workflow(&worktree) {
        eprintln!("adding instructions: {e}");
    }
    Ok(worktree)
}

/// Writes the default `INSTRUCTIONS` block to `AGENTS.md` in `worktree` and the import in an existing `CLAUDE.md`
/// (see `replace_instructions`), then commits only `AGENTS.md`, `CLAUDE.md` when it exists, and their symlink targets
/// inside the worktree: other staged changes stay staged and out of the commit. Makes no commit when nothing
/// changed. A path with uncommitted changes before the restore is restored on disk but left out of the commit, and
/// reported. Errors: restore errors, then the skipped paths, then a commit error, joined with `; `.
pub fn restore_workflow(worktree: &Path) -> Result<(), String> {
    commit_instructions(worktree, replace_instructions, "Restore Slipway agent workflow")
}

/// Adds the `INSTRUCTIONS` block and the `CLAUDE.md` import with `add_instructions`, and commits them as
/// `Add Slipway agent instructions` with the same path and dirty-path rules as `restore_workflow`, so creating a
/// feature or saving its description leaves no instruction file uncommitted.
pub fn add_workflow(worktree: &Path) -> Result<(), String> {
    commit_instructions(worktree, add_instructions, "Add Slipway agent instructions")
}

fn commit_instructions(worktree: &Path, apply: fn(&Path) -> Result<(), String>, message: &str) -> Result<(), String> {
    let root = fs::canonicalize(worktree).map_err(|e| format!("{}: {e}", worktree.display()))?;
    let mut paths: Vec<String> = Vec::new();
    for name in ["AGENTS.md", "CLAUDE.md"] {
        let path = worktree.join(name);
        let meta = fs::symlink_metadata(&path);
        // `CLAUDE.md` is never created, so a missing one is not committed.
        if name == "CLAUDE.md" && meta.is_err() {
            continue;
        }
        let mut add = |p: String| {
            // A `CLAUDE.md` link to `AGENTS.md` names it twice.
            if !paths.contains(&p) {
                paths.push(p);
            }
        };
        if meta.is_ok_and(|m| m.file_type().is_symlink()) {
            // A target outside the worktree is not in this repo, so only the link is committed.
            if let Some(target) =
                fs::canonicalize(&path).ok().and_then(|t| t.strip_prefix(&root).ok().map(Path::to_path_buf))
            {
                add(target.to_string_lossy().into_owned());
            }
        }
        add(name.to_string());
    }
    // A path changed before the restore holds the user's work, so it is not committed. Kept with its content, to
    // report it only when the restore changed it.
    let args: Vec<&str> = paths.iter().map(String::as_str).collect();
    let status =
        git(worktree, &[&["status", "--porcelain=v2", "-z", "--untracked-files=all", "--"][..], &args].concat())?;
    let mut dirty = Vec::new();
    let mut entries = status.split('\0');
    while let Some(e) = entries.next() {
        // v2 entries end with the path, after 8 fields (`1`), 9 (`2`, a rename, then its old path) or 10 (`u`); `?` after 1.
        let fields = match e.as_bytes().first() {
            Some(b'1') => 9,
            Some(b'2') => 10,
            Some(b'u') => 11,
            _ => 2,
        };
        dirty.extend(e.splitn(fields, ' ').nth(fields - 1));
        if e.starts_with('2') {
            dirty.extend(entries.next());
        }
    }
    let dirty: Vec<(&str, Option<Vec<u8>>)> = dirty.into_iter().map(|p| (p, fs::read(worktree.join(p)).ok())).collect();
    let mut errors: Vec<String> = apply(worktree).err().into_iter().collect();
    for (p, before) in &dirty {
        if fs::read(worktree.join(p)).ok() != *before {
            errors.push(format!("{p}: restored, not committed: it had uncommitted changes"));
        }
    }
    let paths: Vec<&str> = paths.iter().map(String::as_str).filter(|p| !dirty.iter().any(|(d, _)| d == p)).collect();
    let commit = || {
        // Untracked ignored paths make `git add` fail, and the user chose not to commit them.
        let ignored = git(
            worktree,
            &[&["ls-files", "-z", "--others", "--ignored", "--exclude-standard", "--"][..], &paths].concat(),
        )?;
        let paths: Vec<&str> = paths.iter().copied().filter(|p| !ignored.split('\0').any(|i| i == *p)).collect();
        // Without paths, `git commit --` would commit everything staged.
        if paths.is_empty() {
            return Ok(());
        }
        git(worktree, &[&["add", "--"][..], &paths].concat())?;
        if git(worktree, &[&["status", "--porcelain", "--"][..], &paths].concat())?.is_empty() {
            return Ok(());
        }
        git(worktree, &[&["commit", "-q", "-m", message, "--"][..], &paths].concat()).map(drop)
    };
    if let Err(e) = commit() {
        errors.push(format!("restored, but not committed: {e}"));
    }
    if errors.is_empty() { Ok(()) } else { Err(errors.join("; ")) }
}

/// `<repos>/<project>` after checking both names and that the project exists.
fn project_root(repos: &Path, project: &str, name: &str) -> Result<PathBuf, String> {
    if valid_name(project) && !valid_name(name) {
        return Err(format!("invalid feature name: {name}"));
    }
    main_root(repos, project)
}

/// `<repos>/<project>` after checking its name and that the project exists.
fn main_root(repos: &Path, project: &str) -> Result<PathBuf, String> {
    if !valid_name(project) {
        return Err(format!("invalid project name: {project}"));
    }
    let root = repos.join(project);
    if !root.join(".git").is_dir() || !root.join("backlog").join("meta.md").is_file() {
        return Err(format!("project not found: {project}"));
    }
    Ok(root)
}

/// Refuses a main worktree that is not on `main` or has a merge, cherry-pick or revert in progress.
fn check_main(root: &Path) -> Result<(), String> {
    // A detached HEAD fails symbolic-ref: also not on main.
    if git(root, &["symbolic-ref", "--short", "HEAD"]).unwrap_or_default() != "main" {
        return Err(format!("{} is not on main", root.display()));
    }
    for head in ["MERGE_HEAD", "CHERRY_PICK_HEAD", "REVERT_HEAD"] {
        if git(root, &["rev-parse", "-q", "--verify", head]).is_ok() {
            return Err(format!("{} has a merge, cherry-pick or revert in progress", root.display()));
        }
    }
    Ok(())
}

/// Writes `description` to `backlog/meta.md` in the main worktree and commits only that file as
/// `Update project description`; other staged changes stay staged. No commit when the text is unchanged.
pub fn set_project_description(repos: &Path, project: &str, description: &str) -> Result<(), String> {
    let root = main_root(repos, project)?;
    check_main(&root)?;
    let backlog = root.join("backlog");
    let meta = backlog.join("meta.md");
    // A symlink would make the write replace the link, or a file outside the project.
    if !fs::symlink_metadata(&backlog).is_ok_and(|m| m.is_dir())
        || !fs::symlink_metadata(&meta).is_ok_and(|m| m.is_file())
    {
        return Err(format!(
            "{} has a backlog/meta.md or a backlog that is not a plain file or folder",
            root.display()
        ));
    }
    write_atomic(&meta, description.as_bytes()).map_err(|e| e.to_string())?;
    // `--ignored`: an ignored meta.md is listed, so the add below reports it rather than nothing being committed.
    if git(&root, &["status", "--porcelain", "--ignored", "--", "backlog/meta.md"])?.is_empty() {
        return Ok(());
    }
    // Added first: a commit with a pathspec refuses a file git does not track yet.
    git(&root, &["add", "--", "backlog/meta.md"])
        .and_then(|_| git(&root, &["commit", "-q", "-m", "Update project description", "--", "backlog/meta.md"]))
        .map(drop)
        .map_err(|e| format!("saved, but not committed: {e}"))
}

/// A feature or phase name: one line of at most 100 characters, not empty once trimmed.
pub(crate) fn check_title(title: &str) -> Result<(), String> {
    let title = title.trim();
    if title.is_empty()
        || title.chars().count() > 100
        || title.chars().any(|c| c.is_control() || matches!(c, '\u{2028}' | '\u{2029}'))
    {
        return Err("feature name must be one line of at most 100 characters".to_string());
    }
    Ok(())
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
    // The reset below must not throw away a merge, cherry-pick or revert the user has in progress.
    check_main(&root)?;
    if !git(&root, &["status", "--porcelain", "--untracked-files=no"])?.is_empty() {
        return Err(format!("{} has uncommitted changes", root.display()));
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
