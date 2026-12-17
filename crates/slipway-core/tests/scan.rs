mod common;

use common::Repos;
use slipway_core::{Status, scan, scan_project};
use std::fs::File;
use std::time::{Duration, UNIX_EPOCH};

/// Sets the creation time of `Example`'s worktree admin folder `id` (the `commondir` mtime) to `secs`.
fn created(r: &Repos, id: &str, secs: u64) {
    let file =
        File::options().write(true).open(r.path().join("Example/.git/worktrees").join(id).join("commondir")).unwrap();
    file.set_modified(UNIX_EPOCH + Duration::from_secs(secs)).unwrap();
}

#[test]
fn scans_open_merged_and_invalid_features() {
    let r = Repos::new();
    r.project("Example", "Example app\r\n");
    r.feature("Example", "new-feature", "# Layout mode\r\n\r\nLayout mode toggle.");
    r.write(
        "Example-new-feature/backlog/new-feature/20-backend.md",
        "---\nstatus: inprogress\n---\n# Backend\n\nHandlers\n",
    );
    r.write("Example-new-feature/backlog/new-feature/10-schema.md", "---\nstatus: done\n---\n# Schema\n");
    r.write("Example-new-feature/backlog/new-feature/notes.md", "no heading");
    r.write("Example-new-feature/backlog/new-feature/readme.txt", "ignored");

    r.feature("Example", "empty-meta", "  \n");
    r.feature("Example", "no-meta", "x");
    // Oldest worktree first; explicit times, so the order does not depend on clock resolution.
    created(&r, "Example-new-feature", 100);
    created(&r, "Example-empty-meta", 200);
    created(&r, "Example-no-meta", 300);
    std::fs::remove_file(r.path().join("Example-no-meta/backlog/no-meta/meta.md")).unwrap();

    // Merged: folder in main's backlog, even though its worktree still exists.
    r.feature("Example", "old-feature", "Old");
    r.write("Example/backlog/old-feature/meta.md", "Old feature");
    r.write("Example/backlog/old-feature/10-backend.md", "---\nstatus: done\n---\n# Old backend\n");

    // Ignored: plain folder, git repo without backlog/meta.md, folder named like a worktree.
    r.write("random/file.txt", "");
    r.git(&["init", "-q", "-b", "main", "Other"]);
    r.write("Example-fake/backlog/fake/meta.md", "not a worktree");

    // A second project with a worktree whose name starts with the first project's name.
    r.project("Example-two", "");
    r.feature("Example-two", "x", "Second");

    let projects = scan(r.path()).unwrap();
    let names: Vec<&str> = projects.iter().map(|p| p.name.as_str()).collect();
    assert_eq!(names, ["Example", "Example-two"]);

    let p = &projects[0];
    assert_eq!(p.description, "Example app");
    assert_eq!(p.path, r.path().join("Example"));

    let open: Vec<(&str, Option<&str>)> = p.features.iter().map(|f| (f.name.as_str(), f.error.as_deref())).collect();
    assert_eq!(
        open,
        [("new-feature", None), ("empty-meta", Some("meta.md is empty")), ("no-meta", Some("meta.md missing"))]
    );

    let titles: Vec<&str> = p.features.iter().map(|f| f.title.as_str()).collect();
    assert_eq!(titles, ["Layout mode", "Empty meta", "No meta"]);
    let f = &p.features[0];
    assert_eq!(f.description, "Layout mode toggle.");
    assert_eq!(f.path, r.path().join("Example-new-feature"));
    let phases: Vec<(&str, &str, Status, bool)> =
        f.phases.iter().map(|ph| (ph.file.as_str(), ph.name.as_str(), ph.status, ph.error.is_some())).collect();
    assert_eq!(
        phases,
        [
            ("10-schema.md", "Schema", Status::Done, false),
            ("20-backend.md", "Backend", Status::Inprogress, false),
            ("notes.md", "notes.md", Status::Todo, true),
        ]
    );
    assert_eq!(f.phases[1].description, "Handlers");
    assert!(f.phases[0].updated_at > 0);

    assert_eq!(p.archive.len(), 1);
    let a = &p.archive[0];
    assert_eq!((a.name.as_str(), a.description.as_str(), a.error.as_deref()), ("old-feature", "Old feature", None));
    assert_eq!(a.title, "Old feature");
    assert_eq!(a.path, r.path().join("Example"));
    assert_eq!(a.phases[0].name, "Old backend");

    let two = &projects[1];
    assert_eq!(two.description, "");
    let open: Vec<&str> = two.features.iter().map(|f| f.name.as_str()).collect();
    assert_eq!(open, ["x"]);
}

#[test]
fn scan_project_by_name() {
    let r = Repos::new();
    r.project("Example", "Example app");
    r.feature("Example", "f", "F");
    let p = scan_project(r.path(), "Example").unwrap().unwrap();
    assert_eq!(p.features[0].name, "f");
    assert!(scan_project(r.path(), "Missing").unwrap().is_none());
}

#[test]
fn matches_gitdir_from_another_machine() {
    let r = Repos::new();
    r.project("Example", "");
    r.write("Example-win/.git", "gitdir: C:\\Users\\me\\repos\\Example\\.git\\worktrees\\Example-win\r\n");
    r.write("Example-win/backlog/win/meta.md", "From Windows");
    let p = scan_project(r.path(), "Example").unwrap().unwrap();
    assert_eq!(p.features[0].name, "win");
    assert_eq!(p.features[0].description, "From Windows");
}

#[test]
fn sorts_open_features_oldest_first() {
    let r = Repos::new();
    r.project("Example", "");
    for name in ["a", "b", "c", "d", "e"] {
        r.feature("Example", name, name);
    }
    created(&r, "Example-a", 300);
    created(&r, "Example-b", 100);
    created(&r, "Example-c", 200);
    created(&r, "Example-d", 200);
    // Undated: no `commondir`.
    std::fs::remove_file(r.path().join("Example/.git/worktrees/Example-e/commondir")).unwrap();
    // A `.git` file from another machine: the time comes from the local admin folder of the same id.
    r.write("Example-win/.git", "gitdir: C:\\Users\\me\\repos\\Example\\.git\\worktrees\\Example-b\r\n");
    r.write("Example-win/backlog/win/meta.md", "From Windows");

    let p = scan_project(r.path(), "Example").unwrap().unwrap();
    let names: Vec<&str> = p.features.iter().map(|f| f.name.as_str()).collect();
    assert_eq!(names, ["b", "win", "c", "d", "a", "e"]);
}
