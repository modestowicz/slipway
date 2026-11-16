mod common;

use std::fs;

use common::Repos;
use slipway_core::{Status, check, set_status, write_atomic};

#[test]
fn atomic_write_replaces_and_leaves_no_temp_file() {
    let r = Repos::new();
    let path = r.write("a.md", "old");
    write_atomic(&path, b"new").unwrap();
    assert_eq!(fs::read_to_string(&path).unwrap(), "new");
    assert_eq!(fs::read_dir(r.path()).unwrap().count(), 1);
}

#[test]
fn set_status_keeps_the_body() {
    let r = Repos::new();
    let path = r.write("10-a.md", "---\r\nstatus: todo\r\n---\r\n# A\r\n\r\nBody\r\n");
    set_status(&path, Status::Blocked).unwrap();
    assert_eq!(fs::read_to_string(&path).unwrap(), "---\r\nstatus: blocked\r\n---\r\n# A\r\n\r\nBody\r\n");
}

#[test]
fn set_status_refuses_invalid_files() {
    let r = Repos::new();
    for (file, content, error) in [
        ("10-a.md", "---\nstatus: todo\n# A\n", "not closed"),
        ("10-a.md", "---\nowner: me\n---\n# A\n", "unknown key: owner"),
        ("notes.md", "# A\n", "file name"),
    ] {
        let path = r.write(file, content);
        assert!(set_status(&path, Status::Done).unwrap_err().contains(error), "{content}");
        assert_eq!(fs::read_to_string(&path).unwrap(), content);
    }
    // An unknown status is fixed, not refused.
    let path = r.write("20-b.md", "---\nstatus: later\n---\n# B\n");
    set_status(&path, Status::Done).unwrap();
    assert_eq!(fs::read_to_string(&path).unwrap(), "---\nstatus: done\n---\n# B\n");
}

#[test]
fn check_lists_errors_per_file() {
    let r = Repos::new();
    r.write("backlog/meta.md", "");
    r.write("backlog/ok/meta.md", "Fine");
    r.write("backlog/ok/10-a.md", "# A");
    r.write("backlog/bad/meta.md", "");
    r.write("backlog/bad/10-a.md", "# A");
    r.write("backlog/bad/10-b.md", "no heading");
    let backlog = r.path().join("backlog");
    let errors = check(&backlog).unwrap();
    let bad = backlog.join("bad");
    assert_eq!(
        errors,
        [
            (bad.join("meta.md"), "meta.md is empty".to_string()),
            (bad.join("10-a.md"), "duplicate number: 10".to_string()),
            (bad.join("10-b.md"), "no # heading; duplicate number: 10".to_string()),
        ]
    );
    assert!(check(&r.path().join("missing")).is_err());
}
