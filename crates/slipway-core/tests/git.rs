mod common;

use std::process::Command;
use std::sync::Once;

use common::Repos;
use slipway_core::{create_feature, create_project, find_git, merge_feature, remove_feature, scan_project};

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

    let worktree = create_feature(r.path(), "Example", "new-feature", "New Feature", "Plan", "## Rules").unwrap();
    assert_eq!(worktree, r.path().join("Example-new-feature"));
    assert_eq!(git_out(&worktree, &["branch", "--show-current"]), "new-feature");
    assert!(std::fs::read_to_string(worktree.join("CLAUDE.md")).unwrap().contains("## Rules"));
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
    create_feature(r.path(), "Example", "a", "T", "A", "R").unwrap();
    r.write("Example/backlog/merged/meta.md", "Merged");
    r.write("Example-taken/file.txt", "");
    r.git(&["-C", "Example", "branch", "b", "main"]);

    let err = |res: Result<_, String>| res.unwrap_err();
    assert!(err(create_project(r.path(), "Example", "")).contains("folder exists"));
    assert!(err(create_project(r.path(), "a/b", "")).contains("invalid project name"));
    assert!(err(create_feature(r.path(), "Example", "a", "T", "A", "R")).contains("folder exists"));
    assert!(err(create_feature(r.path(), "Example", "taken", "T", "T", "R")).contains("folder exists"));
    assert!(err(create_feature(r.path(), "Example", "b", "T", "B", "R")).contains("already exists"));
    assert!(err(create_feature(r.path(), "Example", "merged", "T", "M", "R")).contains("already merged"));
    assert!(err(create_feature(r.path(), "Example", "c", "T", " \n", "R")).contains("description"));
    assert!(err(create_feature(r.path(), "Example", "con", "T", "C", "R")).contains("invalid feature name"));
    assert!(err(create_feature(r.path(), "Missing", "c", "T", "C", "R")).contains("project not found"));
    for title in ["", " ", &"x".repeat(101), "One\nTwo", "A\tB", "A\u{2028}B"] {
        assert!(err(create_feature(r.path(), "Example", "c", title, "C", "R")).contains("feature name must be one line"));
    }
    assert!(!r.path().join("Example-c").exists());
    assert_eq!(git_out(&r.path().join("Example"), &["branch", "--list", "c"]), "");

    let long = "ä".repeat(100);
    let wt = create_feature(r.path(), "Example", "d", &long, "D\n", "R").unwrap();
    assert_eq!(std::fs::read_to_string(wt.join("backlog/d/meta.md")).unwrap(), format!("# {long}\n\nD"));
}

/// Project `Example` and feature `f` with every phase `done` and committed.
fn done_feature(r: &Repos) -> std::path::PathBuf {
    create_project(r.path(), "Example", "Example app").unwrap();
    let wt = create_feature(r.path(), "Example", "f", "T", "Plan", "R").unwrap();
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
    merge_feature(r.path(), "Example", "f").unwrap();
    assert!(merge_feature(r.path(), "Example", "f").unwrap_err().contains("already merged"));
    remove_feature(r.path(), "Example", "f").unwrap();
    assert!(!wt.exists());
    let p = scan_project(r.path(), "Example").unwrap().unwrap();
    assert!(p.features.is_empty());
    assert_eq!(p.archive.len(), 1);
    assert_eq!(p.archive[0].name, "f");
    assert_eq!(p.archive[0].phases.len(), 1);
}

#[test]
fn refuses_to_merge_unfinished_or_dirty_features() {
    git_env();
    let err = |r: &Repos| merge_feature(r.path(), "Example", "f").unwrap_err();

    let r = Repos::new();
    create_project(r.path(), "Example", "").unwrap();
    create_feature(r.path(), "Example", "f", "T", "Plan", "R").unwrap();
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
    assert!(err(&r).contains("merge in progress"));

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
    r.git(&["-C", "Example-f", "add", "-A"]);
    r.git(&["-C", "Example-f", "commit", "-q", "-m", "Feature x"]);
    r.write("Example/x.txt", "main");
    r.git(&["-C", "Example", "add", "x.txt"]);
    r.git(&["-C", "Example", "commit", "-q", "-m", "Main x"]);
    let head = git_out(&r.path().join("Example"), &["rev-parse", "HEAD"]);

    assert!(merge_feature(r.path(), "Example", "f").unwrap_err().contains("CONFLICT"));
    let main = r.path().join("Example");
    assert_eq!(git_out(&main, &["rev-parse", "HEAD"]), head);
    assert_eq!(git_out(&main, &["status", "--porcelain", "--untracked-files=no"]), "");
    assert!(r.path().join("Example-f").exists());
}
