mod common;

use std::fs;

use common::Repos;
use slipway_core::{INSTRUCTIONS, add_instructions, replace_instructions, write_atomic};

fn block() -> String {
    format!("<!-- slipway -->\n{}\n<!-- /slipway -->\n", INSTRUCTIONS.trim_end())
}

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
    assert!(created.ends_with("not here.\n<!-- /slipway -->\n"));
    assert!(INSTRUCTIONS.contains("In the project's main worktree"));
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

#[test]
fn replacing_keeps_what_is_around_the_block() {
    let r = Repos::new();
    // Created when missing.
    replace_instructions(r.path()).unwrap();
    assert_eq!(fs::read_to_string(r.path().join("CLAUDE.md")).unwrap(), block());

    r.write("CLAUDE.md", "A\r\n\r\n<!-- slipway -->\nOld\n<!-- /slipway -->\r\nB\n");
    replace_instructions(r.path()).unwrap();
    assert_eq!(fs::read_to_string(r.path().join("CLAUDE.md")).unwrap(), format!("A\r\n\r\n{}B\n", block()));

    // A block from before end markers runs to the end of the file.
    r.write("CLAUDE.md", "A\n\n<!-- slipway -->\n## Backlog\n\nOld rules\n");
    replace_instructions(r.path()).unwrap();
    assert_eq!(fs::read_to_string(r.path().join("CLAUDE.md")).unwrap(), format!("A\n\n{}", block()));
}

#[cfg(unix)]
#[test]
fn replacing_keeps_a_symlinked_claude_md() {
    let r = Repos::new();
    r.write("AGENTS.md", "Rules\n\n<!-- slipway -->\nOld\n");
    std::os::unix::fs::symlink("AGENTS.md", r.path().join("CLAUDE.md")).unwrap();
    replace_instructions(r.path()).unwrap();
    assert!(fs::symlink_metadata(r.path().join("CLAUDE.md")).unwrap().file_type().is_symlink());
    assert_eq!(fs::read_to_string(r.path().join("AGENTS.md")).unwrap(), format!("Rules\n\n{}", block()));
}

#[test]
fn markers_count_only_at_the_start_of_a_line() {
    let r = Repos::new();
    let before = "The block starts with `<!-- slipway -->`.\n\nKeep me\n\n";
    r.write("CLAUDE.md", &format!("{before}<!-- slipway -->\nOld `<!-- /slipway -->`\n<!-- /slipway -->\nAfter\n"));
    replace_instructions(r.path()).unwrap();
    assert_eq!(fs::read_to_string(r.path().join("CLAUDE.md")).unwrap(), format!("{before}{}After\n", block()));

    let other = Repos::new();
    other.write("CLAUDE.md", "Mentions `<!-- slipway -->`.\n");
    add_instructions(other.path()).unwrap();
    assert_eq!(
        fs::read_to_string(other.path().join("CLAUDE.md")).unwrap(),
        format!("Mentions `<!-- slipway -->`.\n\n{}", block())
    );
}

#[cfg(unix)]
#[test]
fn instructions_refuse_a_link_outside_the_worktree() {
    let r = Repos::new();
    let outside = Repos::new();
    let target = outside.write("AGENTS.md", "Rules\n");
    std::os::unix::fs::symlink(&target, r.path().join("CLAUDE.md")).unwrap();
    let err = "CLAUDE.md: points outside the worktree, not restored";
    assert_eq!(replace_instructions(r.path()).unwrap_err(), err);
    assert_eq!(add_instructions(r.path()).unwrap_err(), err);
    assert_eq!(fs::read_to_string(&target).unwrap(), "Rules\n");
}

#[cfg(unix)]
#[test]
fn add_instructions_refuses_a_broken_link() {
    let r = Repos::new();
    std::os::unix::fs::symlink("missing.md", r.path().join("CLAUDE.md")).unwrap();
    assert_eq!(add_instructions(r.path()).unwrap_err(), "CLAUDE.md: broken link, not restored");
    assert!(!r.path().join("missing.md").exists());
}
