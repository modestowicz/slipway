mod common;

use std::process::Command;
use std::sync::Once;

use common::Repos;
use slipway_core::{create_feature, create_project, find_git, scan_project};

/// The create operations run git with the process environment, so the test identity is set there.
fn git_env() {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        for (k, v) in [
            ("GIT_CONFIG_GLOBAL", "/dev/null"),
            ("GIT_CONFIG_NOSYSTEM", "1"),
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

    let worktree = create_feature(r.path(), "Example", "new-feature", "Plan", "## Rules").unwrap();
    assert_eq!(worktree, r.path().join("Example-new-feature"));
    assert_eq!(git_out(&worktree, &["branch", "--show-current"]), "new-feature");
    assert!(std::fs::read_to_string(worktree.join("CLAUDE.md")).unwrap().contains("## Rules"));

    let p = scan_project(r.path(), "Example").unwrap().unwrap();
    assert_eq!(p.description, "Example app");
    assert_eq!(p.features.len(), 1);
    assert_eq!(p.features[0].name, "new-feature");
    assert_eq!(p.features[0].description, "Plan");
    assert_eq!(p.features[0].error, None);
}

#[test]
fn refuses_conflicts_and_bad_input() {
    git_env();
    let r = Repos::new();
    create_project(r.path(), "Example", "").unwrap();
    create_feature(r.path(), "Example", "a", "A", "R").unwrap();
    r.write("Example/backlog/merged/meta.md", "Merged");
    r.write("Example-taken/file.txt", "");
    r.git(&["-C", "Example", "branch", "b", "main"]);

    let err = |res: Result<_, String>| res.unwrap_err();
    assert!(err(create_project(r.path(), "Example", "")).contains("folder exists"));
    assert!(err(create_project(r.path(), "a/b", "")).contains("invalid project name"));
    assert!(err(create_feature(r.path(), "Example", "a", "A", "R")).contains("folder exists"));
    assert!(err(create_feature(r.path(), "Example", "taken", "T", "R")).contains("folder exists"));
    assert!(err(create_feature(r.path(), "Example", "b", "B", "R")).contains("already exists"));
    assert!(err(create_feature(r.path(), "Example", "merged", "M", "R")).contains("already merged"));
    assert!(err(create_feature(r.path(), "Example", "c", " \n", "R")).contains("description"));
    assert!(err(create_feature(r.path(), "Example", "con", "C", "R")).contains("invalid feature name"));
    assert!(err(create_feature(r.path(), "Missing", "c", "C", "R")).contains("project not found"));
    assert!(!r.path().join("Example-c").exists());
}
