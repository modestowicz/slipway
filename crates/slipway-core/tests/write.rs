mod common;

use std::fs;

use common::Repos;
use slipway_core::{add_instructions, write_atomic};

#[test]
fn atomic_write_replaces_and_leaves_no_temp_file() {
    let r = Repos::new();
    let path = r.write("a.md", "old");
    write_atomic(&path, b"new").unwrap();
    assert_eq!(fs::read_to_string(&path).unwrap(), "new");
    assert_eq!(fs::read_dir(r.path()).unwrap().count(), 1);
}

#[test]
fn instructions_are_added_once() {
    let r = Repos::new();
    add_instructions(r.path()).unwrap();
    let created = fs::read_to_string(r.path().join("CLAUDE.md")).unwrap();
    assert!(created.starts_with("<!-- slipway -->\n## Backlog"));
    add_instructions(r.path()).unwrap();
    assert_eq!(fs::read_to_string(r.path().join("CLAUDE.md")).unwrap(), created);

    let other = Repos::new();
    other.write("CLAUDE.md", "# Project\nRules");
    add_instructions(other.path()).unwrap();
    assert_eq!(fs::read_to_string(other.path().join("CLAUDE.md")).unwrap(), format!("# Project\nRules\n\n{created}"));
}

#[test]
fn instructions_keep_bytes_and_line_endings_before_them() {
    for (before, sep) in [("\n\n", ""), ("A\r\n\r\n", ""), ("A\r\n", "\n"), ("A\n", "\n"), ("A", "\n\n")] {
        let r = Repos::new();
        r.write("CLAUDE.md", before);
        add_instructions(r.path()).unwrap();
        let after = fs::read_to_string(r.path().join("CLAUDE.md")).unwrap();
        assert!(after.starts_with(&format!("{before}{sep}<!-- slipway -->")), "{before:?}: {after:?}");
    }
    // Not UTF-8: appended to, not refused.
    let r = Repos::new();
    fs::write(r.path().join("CLAUDE.md"), b"\xff\n").unwrap();
    add_instructions(r.path()).unwrap();
    assert!(fs::read(r.path().join("CLAUDE.md")).unwrap().starts_with(b"\xff\n\n<!-- slipway -->"));
}

#[cfg(unix)]
#[test]
fn instructions_keep_a_symlinked_claude_md() {
    let r = Repos::new();
    r.write("AGENTS.md", "Rules\n");
    std::os::unix::fs::symlink("AGENTS.md", r.path().join("CLAUDE.md")).unwrap();
    add_instructions(r.path()).unwrap();
    assert!(fs::symlink_metadata(r.path().join("CLAUDE.md")).unwrap().file_type().is_symlink());
    assert!(fs::read_to_string(r.path().join("AGENTS.md")).unwrap().contains("<!-- slipway -->"));
}
