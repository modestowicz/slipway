mod common;

use std::process::Command;
use std::sync::Once;

use common::Repos;
use slipway_core::{
    AGENTS, INSTRUCTIONS, archive_dates, create_feature, create_project, find_git, merge_feature, remove_feature, restore_workflow, scan_project,
    sort_archive,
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
    // The initial commit is empty: backlog files go in with the code.
    assert_eq!(git_out(&root, &["status", "--porcelain"]), "?? backlog/");

    let worktree = create_feature(r.path(), "Example", "new-feature", "New Feature", "Plan").unwrap();
    assert_eq!(worktree, r.path().join("Example-new-feature"));
    assert_eq!(git_out(&worktree, &["branch", "--show-current"]), "new-feature");
    assert!(std::fs::read_to_string(worktree.join("CLAUDE.md")).unwrap().contains(INSTRUCTIONS));
    assert!(worktree.join(".claude/agents/slipway-developer.md").exists());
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
    assert!(err(create_project(r.path(), "Example", "")).contains("folder exists"));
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
    let _ = Command::new("git").args(["-C", r.path().join("Example").to_str().unwrap(), "cherry-pick", "side"]).output();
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
    assert_eq!(git_out(&main, &["status", "--porcelain"]), "?? backlog/");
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
    assert_eq!(git_out(&main, &["status", "--porcelain"]), "?? backlog/");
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
    let claude = std::fs::read_to_string(wt.join("CLAUDE.md")).unwrap();
    r.write("Example-f/CLAUDE.md", &claude.replace("## Backlog", "## Edited"));
    r.write("Example-f/.claude/agents/slipway-reviewer.md", "edited\n");
    r.write("Example-f/code.txt", "code");
    r.git(&["-C", "Example-f", "add", "-A"]);
    r.git(&["-C", "Example-f", "commit", "-q", "-m", "Edits"]);
    r.write("Example-f/other.txt", "staged");
    r.git(&["-C", "Example-f", "add", "other.txt"]);
    r.write("Example-f/code.txt", "changed");
    let old = git_out(&wt, &["rev-parse", "HEAD"]);

    restore_workflow(&wt).unwrap();
    assert_eq!(git_out(&wt, &["log", "-1", "--format=%s%n%P"]), format!("Restore Slipway agent workflow\n{old}"));
    assert_eq!(git_out(&wt, &["show", "--name-only", "--format=", "HEAD"]), ".claude/agents/slipway-reviewer.md\nCLAUDE.md");
    assert_eq!(git_out(&wt, &["diff", "--cached", "--name-only"]), "other.txt");
    assert_eq!(git_out(&wt, &["diff", "--name-only"]), "code.txt");
    assert_eq!(std::fs::read_to_string(wt.join("CLAUDE.md")).unwrap(), claude);
    for (file, content) in AGENTS {
        assert_eq!(std::fs::read_to_string(wt.join(".claude/agents").join(file)).unwrap(), content);
    }
}

#[test]
fn restore_workflow_without_changes_makes_no_commit() {
    git_env();
    let r = Repos::new();
    let wt = committed_feature(&r);
    r.write("Example-f/.claude/agents/slipway-reviewer.md", "edited\n");
    r.git(&["-C", "Example-f", "commit", "-q", "-am", "Edit"]);
    restore_workflow(&wt).unwrap();
    let head = git_out(&wt, &["rev-parse", "HEAD"]);
    restore_workflow(&wt).unwrap();
    assert_eq!(git_out(&wt, &["rev-parse", "HEAD"]), head);
}

#[test]
fn restore_workflow_skips_ignored_agents() {
    git_env();
    let r = Repos::new();
    create_project(r.path(), "Example", "Example app").unwrap();
    let wt = create_feature(r.path(), "Example", "f", "T", "Plan").unwrap();
    r.write("Example-f/.gitignore", ".claude/\n");
    r.git(&["-C", "Example-f", "add", "-A"]);
    r.git(&["-C", "Example-f", "commit", "-q", "-m", "Feature"]);
    r.write("Example-f/.claude/agents/slipway-reviewer.md", "edited\n");
    let head = git_out(&wt, &["rev-parse", "HEAD"]);
    restore_workflow(&wt).unwrap();
    assert_eq!(git_out(&wt, &["rev-parse", "HEAD"]), head);
    assert_eq!(std::fs::read_to_string(wt.join(".claude/agents/slipway-reviewer.md")).unwrap(), AGENTS[1].1);
}

#[cfg(unix)]
#[test]
fn restore_workflow_commits_a_symlink_target_inside_the_worktree() {
    git_env();
    let r = Repos::new();
    let wt = committed_feature(&r);
    let outside = r.write("outside/developer.md", "edited\n");
    std::fs::rename(wt.join("CLAUDE.md"), wt.join("AGENTS.md")).unwrap();
    std::os::unix::fs::symlink("AGENTS.md", wt.join("CLAUDE.md")).unwrap();
    std::fs::remove_file(wt.join(".claude/agents/slipway-developer.md")).unwrap();
    std::os::unix::fs::symlink(&outside, wt.join(".claude/agents/slipway-developer.md")).unwrap();
    r.write("Example-f/AGENTS.md", "Rules\n");
    r.git(&["-C", "Example-f", "add", "-A"]);
    r.git(&["-C", "Example-f", "commit", "-q", "-m", "Links"]);
    let err = restore_workflow(&wt).unwrap_err();
    assert_eq!(err, ".claude/agents/slipway-developer.md: points outside the worktree, not restored");
    assert_eq!(git_out(&wt, &["log", "-1", "--format=%s"]), "Restore Slipway agent workflow");
    assert_eq!(git_out(&wt, &["show", "--name-only", "--format=", "HEAD"]), "AGENTS.md");
    assert!(std::fs::symlink_metadata(wt.join("CLAUDE.md")).unwrap().file_type().is_symlink());
    assert_eq!(git_out(&wt, &["status", "--porcelain"]), "");
    assert_eq!(std::fs::read_to_string(&outside).unwrap(), "edited\n");
}

#[test]
fn restore_workflow_skips_dirty_files() {
    git_env();
    let r = Repos::new();
    let wt = committed_feature(&r);
    let claude = std::fs::read_to_string(wt.join("CLAUDE.md")).unwrap();
    r.write("Example-f/CLAUDE.md", &claude.replace("## Backlog", "## Edited"));
    r.write("Example-f/.claude/agents/slipway-reviewer.md", "edited\n");
    r.git(&["-C", "Example-f", "commit", "-q", "-am", "Edits"]);
    r.write("Example-f/CLAUDE.md", &format!("Mine\n\n{}", claude.replace("## Backlog", "## Edited")));

    let err = restore_workflow(&wt).unwrap_err();
    assert!(err.contains("CLAUDE.md: restored, not committed: it had uncommitted changes"), "{err}");
    assert_eq!(git_out(&wt, &["show", "--name-only", "--format=", "HEAD"]), ".claude/agents/slipway-reviewer.md");
    assert_eq!(std::fs::read_to_string(wt.join("CLAUDE.md")).unwrap(), format!("Mine\n\n{claude}"));
    assert_eq!(git_out(&wt, &["status", "--porcelain"]), "M CLAUDE.md");
}

#[test]
fn restore_workflow_does_not_report_a_dirty_file_it_left_unchanged() {
    git_env();
    let r = Repos::new();
    let wt = committed_feature(&r);
    r.write("Example-f/.claude/agents/slipway-reviewer.md", "edited\n");
    r.git(&["-C", "Example-f", "commit", "-q", "-am", "Edit"]);
    // Uncommitted, and already the default.
    r.write("Example-f/.claude/agents/slipway-reviewer.md", AGENTS[1].1);
    let head = git_out(&wt, &["rev-parse", "HEAD"]);
    restore_workflow(&wt).unwrap();
    assert_eq!(git_out(&wt, &["rev-parse", "HEAD"]), head);
    assert_eq!(git_out(&wt, &["status", "--porcelain"]), "M .claude/agents/slipway-reviewer.md");
}
