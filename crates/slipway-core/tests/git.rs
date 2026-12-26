mod common;

use std::process::Command;
use std::sync::Once;

use common::Repos;
use slipway_core::{
    INSTRUCTIONS, add_workflow, archive_dates, create_feature, create_project, find_git, merge_feature, remove_feature,
    restore_workflow, scan_project, set_project_description, sort_archive,
};

/// The create operations run git with the process environment, so the test identity is set there.
fn git_env() {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        for (k, v) in [
            ("GIT_CONFIG_GLOBAL", "/dev/null"),
            ("GIT_CONFIG_NOSYSTEM", "1"),
            // English messages, for the asserts on git's errors.
            ("LC_ALL", "C"),
            ("GIT_AUTHOR_NAME", "Test"),
            ("GIT_AUTHOR_EMAIL", "test@example.com"),
            ("GIT_COMMITTER_NAME", "Test"),
            ("GIT_COMMITTER_EMAIL", "test@example.com"),
        ] {
            // Safety: set once, before any git command in this test binary reads the environment.
            unsafe { std::env::set_var(k, v) };
        }
    });
}

fn git_out(dir: &std::path::Path, args: &[&str]) -> String {
    let out = Command::new("git").arg("-C").arg(dir).args(args).output().unwrap();
    String::from_utf8(out.stdout).unwrap().trim().to_string()
}

#[test]
fn finds_git() {
    assert!(find_git().unwrap().is_file());
}

#[test]
fn creates_a_project_and_a_feature() {
    git_env();
    let r = Repos::new();
    let root = create_project(r.path(), "Example", "Example app").unwrap();
    assert_eq!(root, r.path().join("Example"));
    assert_eq!(git_out(&root, &["log", "--format=%s"]), "Initialize Example");
    assert_eq!(git_out(&root, &["branch", "--show-current"]), "main");
    // The first commit holds the project file, so a clone has it.
    assert_eq!(git_out(&root, &["ls-files"]), "backlog/meta.md");
    assert_eq!(git_out(&root, &["status", "--porcelain"]), "");

    let worktree = create_feature(r.path(), "Example", "new-feature", "New Feature", "Plan").unwrap();
    assert_eq!(worktree, r.path().join("Example-new-feature"));
    assert_eq!(git_out(&worktree, &["branch", "--show-current"]), "new-feature");
    assert!(std::fs::read_to_string(worktree.join("AGENTS.md")).unwrap().contains(INSTRUCTIONS));
    assert!(!worktree.join("CLAUDE.md").exists());
    assert!(!worktree.join(".claude/agents").exists());
    // The instructions are committed, so only the feature's own files are left to commit.
    assert_eq!(git_out(&worktree, &["log", "-1", "--format=%s"]), "Add Slipway agent instructions");
    assert_eq!(git_out(&worktree, &["show", "--name-only", "--format=", "HEAD"]), "AGENTS.md");
    assert_eq!(git_out(&worktree, &["status", "--porcelain"]), "?? backlog/new-feature/");
    let meta = std::fs::read_to_string(worktree.join("backlog/new-feature/meta.md")).unwrap();
    assert_eq!(meta, "# New Feature\n\nPlan");

    let p = scan_project(r.path(), "Example").unwrap().unwrap();
    assert_eq!(p.description, "Example app");
    assert_eq!(p.features.len(), 1);
    assert_eq!(p.features[0].name, "new-feature");
    assert_eq!(p.features[0].title, "New Feature");
    assert_eq!(p.features[0].description, "Plan");
    assert_eq!(p.features[0].error, None);
}

#[test]
fn refuses_conflicts_and_bad_input() {
    git_env();
    let r = Repos::new();
    create_project(r.path(), "Example", "").unwrap();
    create_feature(r.path(), "Example", "a", "T", "A").unwrap();
    r.write("Example/backlog/merged/meta.md", "Merged");
    r.write("Example-taken/file.txt", "");
    r.git(&["-C", "Example", "branch", "b", "main"]);

    let err = |res: Result<_, String>| res.unwrap_err();
    assert!(err(create_project(r.path(), "Example", "")).contains("project exists"));
    assert!(err(create_project(r.path(), "a/b", "")).contains("invalid project name"));
    assert!(err(create_feature(r.path(), "Example", "a", "T", "A")).contains("folder exists"));
    assert!(err(create_feature(r.path(), "Example", "taken", "T", "T")).contains("folder exists"));
    assert!(err(create_feature(r.path(), "Example", "b", "T", "B")).contains("already exists"));
    assert!(err(create_feature(r.path(), "Example", "merged", "T", "M")).contains("already merged"));
    assert!(err(create_feature(r.path(), "Example", "c", "T", " \n")).contains("description"));
    assert!(err(create_feature(r.path(), "Example", "con", "T", "C")).contains("invalid feature name"));
    assert!(err(create_feature(r.path(), "Missing", "c", "T", "C")).contains("project not found"));
    for title in ["", " ", &"x".repeat(101), "One\nTwo", "A\tB", "A\u{2028}B"] {
        assert!(err(create_feature(r.path(), "Example", "c", title, "C")).contains("feature name must be one line"));
    }
    assert!(!r.path().join("Example-c").exists());
    assert_eq!(git_out(&r.path().join("Example"), &["branch", "--list", "c"]), "");

    let long = "ä".repeat(100);
    let wt = create_feature(r.path(), "Example", "d", &long, "D\n").unwrap();
    assert_eq!(std::fs::read_to_string(wt.join("backlog/d/meta.md")).unwrap(), format!("# {long}\n\nD"));
}

/// `<repos>/<name>`: a git repo on `main` with `app.txt` committed.
fn existing_repo(r: &Repos, name: &str) -> std::path::PathBuf {
    r.git(&["init", "-q", "-b", "main", name]);
    r.write(&format!("{name}/app.txt"), "app");
    r.git(&["-C", name, "add", "app.txt"]);
    r.git(&["-C", name, "commit", "-q", "-m", "App"]);
    r.path().join(name)
}

#[test]
fn adopts_a_clean_git_repo_on_main() {
    git_env();
    let r = Repos::new();
    let root = existing_repo(&r, "Existing");
    r.write("Existing/.gitignore", "build/\n");
    r.git(&["-C", "Existing", "add", ".gitignore"]);
    r.git(&["-C", "Existing", "commit", "-q", "-m", "Ignore build"]);
    r.write("Existing/build/out.txt", "ignored");

    assert_eq!(create_project(r.path(), "Existing", "Existing app").unwrap(), root);
    assert_eq!(git_out(&root, &["log", "-1", "--format=%s"]), "Add Slipway backlog");
    assert_eq!(git_out(&root, &["show", "--name-only", "--format="]), "backlog/meta.md");
    assert_eq!(git_out(&root, &["status", "--porcelain"]), "");
    assert_eq!(scan_project(r.path(), "Existing").unwrap().unwrap().description, "Existing app");

    // An unborn main gets the first commit.
    r.git(&["init", "-q", "-b", "main", "Unborn"]);
    let unborn = create_project(r.path(), "Unborn", "U").unwrap();
    assert_eq!(git_out(&unborn, &["log", "--format=%s"]), "Add Slipway backlog");
    assert_eq!(git_out(&unborn, &["ls-files"]), "backlog/meta.md");
}

#[test]
fn refuses_folders_it_cannot_adopt() {
    git_env();
    let r = Repos::new();
    let refuse = |name: &str, expected: &str| {
        let root = r.path().join(name);
        let before = git_out(&root, &["status", "--porcelain"]);
        let e = create_project(r.path(), name, "D").unwrap_err();
        assert!(e.contains(expected), "{name}: {e}");
        if root.is_dir() {
            assert_eq!(git_out(&root, &["status", "--porcelain"]), before, "{name}");
        }
    };

    r.write("Plain/file.txt", "");
    refuse("Plain", "git init");
    assert!(!r.path().join("Plain/backlog").exists());

    r.git(&["init", "-q", "-b", "master", "Master"]);
    refuse("Master", "must be on branch main, not master");

    existing_repo(&r, "Detached");
    r.git(&["-C", "Detached", "checkout", "-q", "--detach"]);
    refuse("Detached", "must be on branch main");

    existing_repo(&r, "Staged");
    r.write("Staged/app.txt", "changed");
    r.git(&["-C", "Staged", "add", "app.txt"]);
    refuse("Staged", "uncommitted");

    existing_repo(&r, "Unstaged");
    r.write("Unstaged/app.txt", "changed");
    refuse("Unstaged", "uncommitted");

    existing_repo(&r, "Untracked");
    r.write("Untracked/new.txt", "");
    refuse("Untracked", "untracked");

    existing_repo(&r, "Meta");
    r.write("Meta/backlog/meta.md", "Mine");
    refuse("Meta", "project exists");
    assert_eq!(std::fs::read_to_string(r.path().join("Meta/backlog/meta.md")).unwrap(), "Mine");

    existing_repo(&r, "Hidden");
    r.git(&["-C", "Hidden", "config", "status.showUntrackedFiles", "no"]);
    r.write("Hidden/new.txt", "");
    refuse("Hidden", "untracked");

    existing_repo(&r, "Merging");
    r.git(&["-C", "Merging", "checkout", "-q", "-b", "other"]);
    r.git(&["-C", "Merging", "commit", "-q", "--allow-empty", "-m", "Other"]);
    r.git(&["-C", "Merging", "checkout", "-q", "main"]);
    r.git(&["-C", "Merging", "merge", "-q", "--no-commit", "--no-ff", "other"]);
    refuse("Merging", "merge, cherry-pick, revert or rebase in progress");

    r.write("Linked/.git", "gitdir: /elsewhere");
    refuse("Linked", "worktree or submodule");

    r.write("File", "");
    refuse("File", "folder exists");

    #[cfg(unix)]
    {
        use std::os::unix::fs::symlink;
        existing_repo(&r, "Dangling");
        std::fs::create_dir(r.path().join("Dangling/backlog")).unwrap();
        symlink("missing", r.path().join("Dangling/backlog/meta.md")).unwrap();
        r.git(&["-C", "Dangling", "add", "backlog/meta.md"]);
        r.git(&["-C", "Dangling", "commit", "-q", "-m", "Link"]);
        refuse("Dangling", "backlog/meta.md");
        assert!(std::fs::symlink_metadata(r.path().join("Dangling/backlog/meta.md")).unwrap().is_symlink());

        existing_repo(&r, "Target");
        symlink(r.path().join("Target"), r.path().join("Symlinked")).unwrap();
        refuse("Symlinked", "is a symlink");
        assert!(!r.path().join("Target/backlog").exists());
    }

    for name in ["Master", "Detached", "Staged", "Unstaged", "Untracked", "Hidden", "Merging", "Linked"] {
        assert!(!r.path().join(name).join("backlog").exists(), "{name}");
    }
}

#[test]
fn refuses_an_empty_git_folder_inside_another_repo() {
    git_env();
    let r = Repos::new();
    r.git(&["init", "-q", "-b", "main"]);
    std::fs::create_dir_all(r.path().join("Inner/.git")).unwrap();
    let e = create_project(r.path(), "Inner", "D").unwrap_err();
    assert!(e.contains("is not a git repository"), "{e}");
    assert!(!r.path().join("Inner/backlog").exists());
    assert_eq!(git_out(r.path(), &["status", "--porcelain"]), "");
}

#[cfg(unix)]
#[test]
fn rolls_back_a_failed_adopt() {
    use std::os::unix::fs::PermissionsExt;
    git_env();
    let r = Repos::new();
    let root = existing_repo(&r, "Existing");
    let hook = root.join(".git/hooks/pre-commit");
    std::fs::create_dir_all(hook.parent().unwrap()).unwrap();
    std::fs::write(&hook, "#!/bin/sh\necho hook refused >&2\nexit 1\n").unwrap();
    std::fs::set_permissions(&hook, std::fs::Permissions::from_mode(0o755)).unwrap();
    let head = git_out(&root, &["rev-parse", "HEAD"]);

    assert!(create_project(r.path(), "Existing", "D").unwrap_err().contains("hook refused"));
    assert!(!root.join("backlog").exists());
    assert_eq!(git_out(&root, &["status", "--porcelain"]), "");
    assert_eq!(git_out(&root, &["rev-parse", "HEAD"]), head);
    assert!(root.join(".git").is_dir());
}

/// Project `Example` and feature `f` with every phase `done` and committed.
fn done_feature(r: &Repos) -> std::path::PathBuf {
    create_project(r.path(), "Example", "Example app").unwrap();
    let wt = create_feature(r.path(), "Example", "f", "T", "Plan").unwrap();
    r.write("Example-f/backlog/f/10-a.md", "---\nstatus: done\n---\n# A\n");
    r.git(&["-C", "Example-f", "add", "-A"]);
    r.git(&["-C", "Example-f", "commit", "-q", "-m", "Phase A"]);
    wt
}

#[test]
fn merges_and_removes_a_feature() {
    git_env();
    let r = Repos::new();
    let wt = done_feature(&r);
    r.write("Example-f/code.txt", "code");
    r.git(&["-C", "Example-f", "add", "-A"]);
    r.git(&["-C", "Example-f", "commit", "-q", "-m", "Code"]);
    let main = r.path().join("Example");
    let old = git_out(&main, &["rev-parse", "HEAD"]);
    // Refused with `--squash` unless the merge passes `--ff`.
    r.git(&["-C", "Example", "config", "merge.ff", "false"]);
    merge_feature(r.path(), "Example", "f").unwrap();
    // One squashed commit on top of main, named after the feature.
    assert_eq!(git_out(&main, &["log", "-1", "--format=%s"]), "T");
    assert_eq!(git_out(&main, &["log", "-1", "--format=%P"]), old);
    assert_eq!(std::fs::read_to_string(main.join("code.txt")).unwrap(), "code");
    assert!(merge_feature(r.path(), "Example", "f").unwrap_err().contains("already merged"));
    remove_feature(r.path(), "Example", "f", false).unwrap();
    assert!(!wt.exists());
    assert!(!branch_exists(&main, "f"));
    let p = scan_project(r.path(), "Example").unwrap().unwrap();
    assert!(p.features.is_empty());
    assert_eq!(p.archive.len(), 1);
    assert_eq!(p.archive[0].name, "f");
    assert_eq!(p.archive[0].phases.len(), 1);
}

fn branch_exists(root: &std::path::Path, name: &str) -> bool {
    Command::new("git")
        .arg("-C")
        .arg(root)
        .args(["rev-parse", "--verify", "-q", &format!("refs/heads/{name}")])
        .output()
        .unwrap()
        .status
        .success()
}

#[test]
fn removes_an_unmerged_feature_with_changes() {
    git_env();
    let r = Repos::new();
    let wt = done_feature(&r);
    let main = r.path().join("Example");
    let old = git_out(&main, &["rev-parse", "HEAD"]);
    r.write("Example-f/backlog/f/10-a.md", "changed");
    r.write("Example-f/untracked.txt", "new");
    remove_feature(r.path(), "Example", "f", true).unwrap();
    assert!(!wt.exists());
    assert!(!branch_exists(&main, "f"));
    assert_eq!(git_out(&main, &["rev-parse", "HEAD"]), old);
    let p = scan_project(r.path(), "Example").unwrap().unwrap();
    assert!(p.features.is_empty());
    assert!(p.archive.is_empty());
}

#[test]
fn keeps_a_dirty_feature_without_force() {
    git_env();
    let r = Repos::new();
    let wt = done_feature(&r);
    r.write("Example-f/untracked.txt", "new");
    let e = remove_feature(r.path(), "Example", "f", false).unwrap_err();
    assert!(e.starts_with("the worktree was not removed"), "{e}");
    assert!(wt.join("untracked.txt").exists());
    assert!(branch_exists(&r.path().join("Example"), "f"));
}

#[test]
fn reports_a_branch_that_was_not_deleted() {
    git_env();
    let r = Repos::new();
    let wt = done_feature(&r);
    r.write("Example/.git/refs/heads/f.lock", "");
    let e = remove_feature(r.path(), "Example", "f", true).unwrap_err();
    assert!(e.starts_with("the branch was not deleted"), "{e}");
    assert!(!wt.exists());
}

#[test]
fn refuses_to_merge_unfinished_or_dirty_features() {
    git_env();
    let err = |r: &Repos| merge_feature(r.path(), "Example", "f").unwrap_err();

    let r = Repos::new();
    create_project(r.path(), "Example", "").unwrap();
    create_feature(r.path(), "Example", "f", "T", "Plan").unwrap();
    r.git(&["-C", "Example-f", "add", "-A"]);
    r.git(&["-C", "Example-f", "commit", "-q", "-m", "Plan"]);
    assert!(err(&r).contains("no phases"));
    r.write("Example-f/backlog/f/meta.md", "");
    r.git(&["-C", "Example-f", "commit", "-qam", "Empty"]);
    assert!(err(&r).contains("meta.md is empty"));
    r.write("Example-f/backlog/f/meta.md", "Plan");
    r.git(&["-C", "Example-f", "commit", "-qam", "Plan"]);
    r.write("Example-f/backlog/f/10-a.md", "# A\n");
    r.git(&["-C", "Example-f", "add", "-A"]);
    r.git(&["-C", "Example-f", "commit", "-q", "-m", "A"]);
    assert!(err(&r).contains("phase not done: 10-a.md"));
    r.write("Example-f/backlog/f/10-a.md", "---\nstatus: done\n---\nno heading\n");
    r.git(&["-C", "Example-f", "commit", "-qam", "Invalid"]);
    assert!(err(&r).contains("phase not done: 10-a.md"));

    let r = Repos::new();
    done_feature(&r);
    r.write("Example-f/notes.txt", "");
    assert!(err(&r).contains("Example-f has uncommitted changes"));

    let r = Repos::new();
    done_feature(&r);
    r.git(&["-C", "Example-f", "checkout", "-q", "-b", "other"]);
    assert!(err(&r).contains("Example-f is not on f"));

    let r = Repos::new();
    done_feature(&r);
    // A merge with no changes to commit yet: only MERGE_HEAD tells it.
    r.git(&["-C", "Example", "checkout", "-q", "-b", "side"]);
    r.write("Example/y.txt", "y");
    r.git(&["-C", "Example", "add", "y.txt"]);
    r.git(&["-C", "Example", "commit", "-q", "-m", "Side y"]);
    r.git(&["-C", "Example", "checkout", "-q", "main"]);
    r.git(&["-C", "Example", "merge", "-q", "--no-commit", "-s", "ours", "side"]);
    assert!(err(&r).contains("merge, cherry-pick or revert in progress"));

    let r = Repos::new();
    done_feature(&r);
    // A cherry-pick stopped on a conflict, its files then restored by hand: only CHERRY_PICK_HEAD tells it.
    r.write("Example/y.txt", "main");
    r.git(&["-C", "Example", "add", "y.txt"]);
    r.git(&["-C", "Example", "commit", "-q", "-m", "Main y"]);
    r.git(&["-C", "Example", "checkout", "-q", "-b", "side", "HEAD~1"]);
    r.write("Example/y.txt", "side");
    r.git(&["-C", "Example", "add", "y.txt"]);
    r.git(&["-C", "Example", "commit", "-q", "-m", "Side y"]);
    r.git(&["-C", "Example", "checkout", "-q", "main"]);
    let _ =
        Command::new("git").args(["-C", r.path().join("Example").to_str().unwrap(), "cherry-pick", "side"]).output();
    r.git(&["-C", "Example", "checkout", "-q", "HEAD", "--", "y.txt"]);
    assert!(err(&r).contains("merge, cherry-pick or revert in progress"));

    let r = Repos::new();
    done_feature(&r);
    r.write("Example/code.txt", "");
    r.git(&["-C", "Example", "add", "code.txt"]);
    assert!(err(&r).contains("Example has uncommitted changes"));

    let r = Repos::new();
    done_feature(&r);
    r.git(&["-C", "Example", "checkout", "-q", "-b", "other"]);
    assert!(err(&r).contains("is not on main"));
    assert!(merge_feature(r.path(), "Example", "missing").unwrap_err().contains("feature not found"));
}

#[test]
fn a_conflict_leaves_main_clean_on_its_old_commit() {
    git_env();
    let r = Repos::new();
    done_feature(&r);
    r.write("Example-f/x.txt", "feature");
    r.write("Example-f/only-feature.txt", "feature");
    r.git(&["-C", "Example-f", "add", "-A"]);
    r.git(&["-C", "Example-f", "commit", "-q", "-m", "Feature x"]);
    r.write("Example/x.txt", "main");
    r.git(&["-C", "Example", "add", "x.txt"]);
    r.git(&["-C", "Example", "commit", "-q", "-m", "Main x"]);
    let head = git_out(&r.path().join("Example"), &["rev-parse", "HEAD"]);

    assert!(merge_feature(r.path(), "Example", "f").unwrap_err().contains("CONFLICT"));
    let main = r.path().join("Example");
    assert_eq!(git_out(&main, &["rev-parse", "HEAD"]), head);
    // Untracked files too: the squash added only-feature.txt, the reset must remove it.
    assert_eq!(git_out(&main, &["status", "--porcelain"]), "");
    assert!(r.path().join("Example-f").exists());
}

#[cfg(unix)]
#[test]
fn a_failed_commit_leaves_main_clean_on_its_old_commit() {
    use std::os::unix::fs::PermissionsExt;
    git_env();
    let r = Repos::new();
    done_feature(&r);
    let main = r.path().join("Example");
    let head = git_out(&main, &["rev-parse", "HEAD"]);
    let hook = main.join(".git/hooks/pre-commit");
    std::fs::create_dir_all(hook.parent().unwrap()).unwrap();
    std::fs::write(&hook, "#!/bin/sh\necho hook refused >&2\nexit 1\n").unwrap();
    std::fs::set_permissions(&hook, std::fs::Permissions::from_mode(0o755)).unwrap();

    assert!(merge_feature(r.path(), "Example", "f").unwrap_err().contains("hook refused"));
    assert_eq!(git_out(&main, &["rev-parse", "HEAD"]), head);
    assert_eq!(git_out(&main, &["status", "--porcelain"]), "");
    assert!(r.path().join("Example-f").exists());
}

/// Commits `rel` (relative to `main`) with the committer date `time` (Unix seconds).
fn commit_at(main: &std::path::Path, rel: &str, time: u64) {
    std::fs::create_dir_all(main.join(rel).parent().unwrap()).unwrap();
    std::fs::write(main.join(rel), format!("# {time}\n")).unwrap();
    git_out(main, &["add", rel]);
    let out = Command::new("git")
        .arg("-C")
        .arg(main)
        .args(["commit", "-q", "-m", rel])
        .env("GIT_COMMITTER_DATE", format!("@{time} +0000"))
        .output()
        .unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
}

#[test]
fn sorts_the_archive_by_last_commit() {
    git_env();
    let r = Repos::new();
    let main = create_project(r.path(), "Example", "Example app").unwrap();
    assert!(archive_dates(&main).unwrap().is_empty());
    commit_at(&main, "backlog/a/meta.md", 1000);
    commit_at(&main, "backlog/c/meta.md", 2000);
    commit_at(&main, "backlog/b/meta.md", 3000);
    commit_at(&main, "backlog/meta.md", 3500);
    // A later commit to the oldest feature moves it to the top.
    commit_at(&main, "backlog/a/10-x.md", 4000);
    r.write("Example/backlog/u/meta.md", "# U\n");

    let dates = archive_dates(&main).unwrap();
    assert_eq!(dates.len(), 3);
    assert_eq!((dates["a"], dates["b"], dates["c"]), (4000, 3000, 2000));
    let mut archive = scan_project(r.path(), "Example").unwrap().unwrap().archive;
    sort_archive(&mut archive, &dates);
    let names: Vec<&str> = archive.iter().map(|f| f.name.as_str()).collect();
    assert_eq!(names, ["a", "b", "c", "u"]);
}

#[test]
fn archive_dates_without_commits() {
    git_env();
    let r = Repos::new();
    r.git(&["init", "-q", "-b", "main", "Empty"]);
    assert!(archive_dates(&r.path().join("Empty")).is_err());
}

/// Feature `f` from `create_feature`, with its files committed.
fn committed_feature(r: &Repos) -> std::path::PathBuf {
    create_project(r.path(), "Example", "Example app").unwrap();
    let wt = create_feature(r.path(), "Example", "f", "T", "Plan").unwrap();
    r.git(&["-C", "Example-f", "add", "-A"]);
    r.git(&["-C", "Example-f", "commit", "-q", "-m", "Feature"]);
    wt
}

#[test]
fn restore_workflow_commits_only_its_files() {
    git_env();
    let r = Repos::new();
    let wt = committed_feature(&r);
    // Edited and committed, so the restore has something to commit.
    let agents = std::fs::read_to_string(wt.join("AGENTS.md")).unwrap();
    r.write("Example-f/AGENTS.md", &agents.replace("## Backlog", "## Edited"));
    // An agent file from an older Slipway is left alone.
    r.write("Example-f/.claude/agents/slipway-developer.md", "old agent\n");
    r.write("Example-f/code.txt", "code");
    r.git(&["-C", "Example-f", "add", "-A"]);
    r.git(&["-C", "Example-f", "commit", "-q", "-m", "Edits"]);
    r.write("Example-f/other.txt", "staged");
    r.git(&["-C", "Example-f", "add", "other.txt"]);
    r.write("Example-f/code.txt", "changed");
    let old = git_out(&wt, &["rev-parse", "HEAD"]);

    restore_workflow(&wt).unwrap();
    assert_eq!(git_out(&wt, &["log", "-1", "--format=%s%n%P"]), format!("Restore Slipway agent workflow\n{old}"));
    assert_eq!(git_out(&wt, &["show", "--name-only", "--format=", "HEAD"]), "AGENTS.md");
    assert_eq!(git_out(&wt, &["diff", "--cached", "--name-only"]), "other.txt");
    assert_eq!(git_out(&wt, &["diff", "--name-only"]), "code.txt");
    assert_eq!(std::fs::read_to_string(wt.join("AGENTS.md")).unwrap(), agents);
    assert_eq!(std::fs::read_to_string(wt.join(".claude/agents/slipway-developer.md")).unwrap(), "old agent\n");
}

#[test]
fn restore_workflow_without_changes_makes_no_commit() {
    git_env();
    let r = Repos::new();
    let wt = committed_feature(&r);
    let agents = std::fs::read_to_string(wt.join("AGENTS.md")).unwrap();
    r.write("Example-f/AGENTS.md", &agents.replace("## Backlog", "## Edited"));
    r.git(&["-C", "Example-f", "commit", "-q", "-am", "Edit"]);
    restore_workflow(&wt).unwrap();
    let head = git_out(&wt, &["rev-parse", "HEAD"]);
    restore_workflow(&wt).unwrap();
    assert_eq!(git_out(&wt, &["rev-parse", "HEAD"]), head);
}

#[test]
fn restore_workflow_skips_an_ignored_agents_md() {
    git_env();
    let r = Repos::new();
    create_project(r.path(), "Example", "Example app").unwrap();
    let wt = create_feature(r.path(), "Example", "f", "T", "Plan").unwrap();
    r.write("Example-f/.gitignore", "AGENTS.md\n");
    // `create_feature` committed it, and only an untracked file is ignored.
    r.git(&["-C", "Example-f", "rm", "-q", "--cached", "AGENTS.md"]);
    r.git(&["-C", "Example-f", "add", "-A"]);
    r.git(&["-C", "Example-f", "commit", "-q", "-m", "Feature"]);
    r.write("Example-f/AGENTS.md", "edited\n");
    let head = git_out(&wt, &["rev-parse", "HEAD"]);
    restore_workflow(&wt).unwrap();
    assert_eq!(git_out(&wt, &["rev-parse", "HEAD"]), head);
    assert!(std::fs::read_to_string(wt.join("AGENTS.md")).unwrap().contains(INSTRUCTIONS));
}

#[cfg(unix)]
#[test]
fn restore_workflow_commits_a_symlink_target_inside_the_worktree() {
    git_env();
    let r = Repos::new();
    let wt = committed_feature(&r);
    // `CLAUDE.md` linked to `AGENTS.md`: `AGENTS.md` once, and no import.
    std::os::unix::fs::symlink("AGENTS.md", wt.join("CLAUDE.md")).unwrap();
    r.write("Example-f/AGENTS.md", "Rules\n");
    r.git(&["-C", "Example-f", "add", "-A"]);
    r.git(&["-C", "Example-f", "commit", "-q", "-m", "Link"]);
    restore_workflow(&wt).unwrap();
    assert_eq!(git_out(&wt, &["log", "-1", "--format=%s"]), "Restore Slipway agent workflow");
    assert_eq!(git_out(&wt, &["show", "--name-only", "--format=", "HEAD"]), "AGENTS.md");
    assert!(std::fs::symlink_metadata(wt.join("CLAUDE.md")).unwrap().file_type().is_symlink());
    assert_eq!(git_out(&wt, &["status", "--porcelain"]), "");

    // `AGENTS.md` linked to a file inside: the target is committed.
    std::fs::remove_file(wt.join("CLAUDE.md")).unwrap();
    std::fs::rename(wt.join("AGENTS.md"), wt.join("docs.md")).unwrap();
    std::os::unix::fs::symlink("docs.md", wt.join("AGENTS.md")).unwrap();
    r.write("Example-f/docs.md", "Rules\n");
    r.git(&["-C", "Example-f", "add", "-A"]);
    r.git(&["-C", "Example-f", "commit", "-q", "-m", "Link"]);
    restore_workflow(&wt).unwrap();
    assert_eq!(git_out(&wt, &["show", "--name-only", "--format=", "HEAD"]), "docs.md");
    assert_eq!(git_out(&wt, &["status", "--porcelain"]), "");
}

#[test]
fn restore_workflow_moves_an_old_block_out_of_claude_md() {
    git_env();
    let r = Repos::new();
    let wt = committed_feature(&r);
    r.write("Example-f/CLAUDE.md", "# Rules\n\n<!-- slipway -->\nOld\n<!-- /slipway -->\n");
    let agents = std::fs::read_to_string(wt.join("AGENTS.md")).unwrap();
    r.write("Example-f/AGENTS.md", &agents.replace("## Backlog", "## Edited"));
    r.git(&["-C", "Example-f", "add", "-A"]);
    r.git(&["-C", "Example-f", "commit", "-q", "-m", "Old block"]);
    restore_workflow(&wt).unwrap();
    assert_eq!(git_out(&wt, &["log", "-1", "--format=%s"]), "Restore Slipway agent workflow");
    assert_eq!(git_out(&wt, &["show", "--name-only", "--format=", "HEAD"]), "AGENTS.md\nCLAUDE.md");
    assert_eq!(std::fs::read_to_string(wt.join("CLAUDE.md")).unwrap(), "# Rules\n\n@AGENTS.md\n");
    assert_eq!(std::fs::read_to_string(wt.join("AGENTS.md")).unwrap(), agents);
    assert_eq!(git_out(&wt, &["status", "--porcelain"]), "");
}

#[test]
fn restore_workflow_skips_a_dirty_agents_md() {
    git_env();
    let r = Repos::new();
    let wt = committed_feature(&r);
    let agents = std::fs::read_to_string(wt.join("AGENTS.md")).unwrap();
    r.write("Example-f/AGENTS.md", &agents.replace("## Backlog", "## Edited"));
    r.git(&["-C", "Example-f", "commit", "-q", "-am", "Edits"]);
    r.write("Example-f/AGENTS.md", &format!("Mine\n\n{}", agents.replace("## Backlog", "## Edited")));
    let head = git_out(&wt, &["rev-parse", "HEAD"]);

    let err = restore_workflow(&wt).unwrap_err();
    assert_eq!(err, "AGENTS.md: restored, not committed: it had uncommitted changes");
    assert_eq!(git_out(&wt, &["rev-parse", "HEAD"]), head);
    assert_eq!(std::fs::read_to_string(wt.join("AGENTS.md")).unwrap(), format!("Mine\n\n{agents}"));
    assert_eq!(git_out(&wt, &["status", "--porcelain"]), "M AGENTS.md");
}

#[test]
fn restore_workflow_does_not_report_a_dirty_file_it_left_unchanged() {
    git_env();
    let r = Repos::new();
    let wt = committed_feature(&r);
    let agents = std::fs::read_to_string(wt.join("AGENTS.md")).unwrap();
    r.write("Example-f/AGENTS.md", &agents.replace("## Backlog", "## Edited"));
    r.git(&["-C", "Example-f", "commit", "-q", "-am", "Edit"]);
    // Uncommitted, and already the default.
    r.write("Example-f/AGENTS.md", &agents);
    let head = git_out(&wt, &["rev-parse", "HEAD"]);
    restore_workflow(&wt).unwrap();
    assert_eq!(git_out(&wt, &["rev-parse", "HEAD"]), head);
    assert_eq!(git_out(&wt, &["status", "--porcelain"]), "M AGENTS.md");
}

#[test]
fn create_feature_commits_the_move_of_an_old_block() {
    git_env();
    let r = Repos::new();
    create_project(r.path(), "Example", "Example app").unwrap();
    r.write("Example/CLAUDE.md", "# Rules\n\n<!-- slipway -->\nOld\n<!-- /slipway -->\n");
    r.git(&["-C", "Example", "add", "-A"]);
    r.git(&["-C", "Example", "commit", "-q", "-m", "Old block"]);
    let wt = create_feature(r.path(), "Example", "f", "T", "Plan").unwrap();
    assert_eq!(
        git_out(&wt, &["show", "--name-only", "--format=%s", "HEAD"]),
        "Add Slipway agent instructions\n\nAGENTS.md\nCLAUDE.md"
    );
    assert_eq!(std::fs::read_to_string(wt.join("CLAUDE.md")).unwrap(), "# Rules\n\n@AGENTS.md\n");
    // Once the plan is committed, the feature is clean, so it can be merged.
    r.git(&["-C", "Example-f", "add", "-A"]);
    r.git(&["-C", "Example-f", "commit", "-q", "-m", "Plan"]);
    assert_eq!(git_out(&wt, &["status", "--porcelain"]), "");
}

#[test]
fn add_workflow_commits_only_clean_instruction_files() {
    git_env();
    let r = Repos::new();
    let wt = committed_feature(&r);
    // A feature from before `AGENTS.md`: the block is committed in `CLAUDE.md`.
    std::fs::remove_file(wt.join("AGENTS.md")).unwrap();
    r.write("Example-f/CLAUDE.md", "<!-- slipway -->\nOld\n<!-- /slipway -->\n");
    r.git(&["-C", "Example-f", "add", "-A"]);
    r.git(&["-C", "Example-f", "commit", "-q", "-m", "Old"]);
    r.write("Example-f/backlog/f/meta.md", "# T\n\nNew plan");
    add_workflow(&wt).unwrap();
    assert_eq!(
        git_out(&wt, &["show", "--name-only", "--format=%s", "HEAD"]),
        "Add Slipway agent instructions\n\nAGENTS.md\nCLAUDE.md"
    );
    assert_eq!(git_out(&wt, &["status", "--porcelain"]), "M backlog/f/meta.md");
    // Nothing to add: no commit.
    let head = git_out(&wt, &["rev-parse", "HEAD"]);
    add_workflow(&wt).unwrap();
    assert_eq!(git_out(&wt, &["rev-parse", "HEAD"]), head);
}

#[test]
fn sets_the_project_description() {
    git_env();
    let r = Repos::new();
    let root = create_project(r.path(), "Example", "Old").unwrap();
    r.write("Example/code.txt", "");
    r.git(&["-C", "Example", "add", "code.txt"]);

    set_project_description(r.path(), "Example", "New\n\nMore").unwrap();
    assert_eq!(scan_project(r.path(), "Example").unwrap().unwrap().description, "New\n\nMore");
    assert_eq!(git_out(&root, &["log", "-1", "--format=%s"]), "Update project description");
    assert_eq!(git_out(&root, &["show", "--name-only", "--format=", "HEAD"]), "backlog/meta.md");
    // Another staged file stays staged and out of the commit.
    assert_eq!(git_out(&root, &["status", "--porcelain"]), "A  code.txt");

    set_project_description(r.path(), "Example", "").unwrap();
    assert_eq!(std::fs::read_to_string(root.join("backlog/meta.md")).unwrap(), "");
    let count = git_out(&root, &["rev-list", "--count", "HEAD"]);
    assert_eq!(count, "3");
    set_project_description(r.path(), "Example", "").unwrap();
    assert_eq!(git_out(&root, &["rev-list", "--count", "HEAD"]), count);
}

#[test]
fn refuses_to_set_the_description_off_main() {
    git_env();
    let r = Repos::new();
    let root = create_project(r.path(), "Example", "Old").unwrap();
    r.git(&["-C", "Example", "checkout", "-q", "-b", "other"]);
    let e = set_project_description(r.path(), "Example", "New").unwrap_err();
    assert!(e.contains("is not on main"), "{e}");
    assert_eq!(std::fs::read_to_string(root.join("backlog/meta.md")).unwrap(), "Old");
    assert_eq!(set_project_description(r.path(), "Missing", "New").unwrap_err(), "project not found: Missing");
    assert_eq!(set_project_description(r.path(), "../x", "New").unwrap_err(), "invalid project name: ../x");
}

#[cfg(unix)]
#[test]
fn refuses_to_set_the_description_through_a_symlink() {
    git_env();
    let r = Repos::new();
    let root = create_project(r.path(), "Example", "Old").unwrap();
    r.write("outside/meta.md", "Outside");
    std::fs::remove_file(root.join("backlog/meta.md")).unwrap();
    std::os::unix::fs::symlink(r.path().join("outside/meta.md"), root.join("backlog/meta.md")).unwrap();
    assert!(set_project_description(r.path(), "Example", "New").unwrap_err().contains("not a plain file or folder"));
    std::fs::remove_file(root.join("backlog/meta.md")).unwrap();
    std::fs::remove_dir(root.join("backlog")).unwrap();
    std::os::unix::fs::symlink(r.path().join("outside"), root.join("backlog")).unwrap();
    assert!(set_project_description(r.path(), "Example", "New").unwrap_err().contains("not a plain file or folder"));
    assert_eq!(std::fs::read_to_string(r.path().join("outside/meta.md")).unwrap(), "Outside");
}

#[test]
fn reports_an_ignored_description() {
    git_env();
    let r = Repos::new();
    let root = create_project(r.path(), "Example", "Old").unwrap();
    r.git(&["-C", "Example", "rm", "-q", "--cached", "backlog/meta.md"]);
    r.write("Example/.gitignore", "backlog/\n");
    r.git(&["-C", "Example", "add", ".gitignore"]);
    r.git(&["-C", "Example", "commit", "-q", "-m", "Ignore"]);
    let e = set_project_description(r.path(), "Example", "New").unwrap_err();
    assert!(e.starts_with("saved, but not committed: "), "{e}");
    assert_eq!(git_out(&root, &["log", "-1", "--format=%s"]), "Ignore");
}
