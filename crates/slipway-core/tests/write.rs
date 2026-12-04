mod common;

use std::fs;

use common::Repos;
use slipway_core::{AGENTS, DEFAULT_INSTRUCTIONS, add_agents, add_instructions, check_instructions, replace_instructions, write_atomic};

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
    add_instructions(r.path(), DEFAULT_INSTRUCTIONS).unwrap();
    let created = fs::read_to_string(r.path().join("CLAUDE.md")).unwrap();
    assert!(created.starts_with("<!-- slipway -->\n## Backlog"));
    assert!(created.ends_with("and stop implementation.\n<!-- /slipway -->\n"));
    add_instructions(r.path(), DEFAULT_INSTRUCTIONS).unwrap();
    assert_eq!(fs::read_to_string(r.path().join("CLAUDE.md")).unwrap(), created);

    let other = Repos::new();
    other.write("CLAUDE.md", "# Project\nRules");
    add_instructions(other.path(), DEFAULT_INSTRUCTIONS).unwrap();
    assert_eq!(fs::read_to_string(other.path().join("CLAUDE.md")).unwrap(), format!("# Project\nRules\n\n{created}"));
}

#[test]
fn instructions_keep_bytes_and_line_endings_before_them() {
    for (before, sep) in [("\n\n", ""), ("A\r\n\r\n", ""), ("A\r\n", "\n"), ("A\n", "\n"), ("A", "\n\n")] {
        let r = Repos::new();
        r.write("CLAUDE.md", before);
        add_instructions(r.path(), DEFAULT_INSTRUCTIONS).unwrap();
        let after = fs::read_to_string(r.path().join("CLAUDE.md")).unwrap();
        assert!(after.starts_with(&format!("{before}{sep}<!-- slipway -->")), "{before:?}: {after:?}");
    }
    // Not UTF-8: appended to, not refused.
    let r = Repos::new();
    fs::write(r.path().join("CLAUDE.md"), b"\xff\n").unwrap();
    add_instructions(r.path(), DEFAULT_INSTRUCTIONS).unwrap();
    assert!(fs::read(r.path().join("CLAUDE.md")).unwrap().starts_with(b"\xff\n\n<!-- slipway -->"));
}

#[cfg(unix)]
#[test]
fn instructions_keep_a_symlinked_claude_md() {
    let r = Repos::new();
    r.write("AGENTS.md", "Rules\n");
    std::os::unix::fs::symlink("AGENTS.md", r.path().join("CLAUDE.md")).unwrap();
    add_instructions(r.path(), DEFAULT_INSTRUCTIONS).unwrap();
    assert!(fs::symlink_metadata(r.path().join("CLAUDE.md")).unwrap().file_type().is_symlink());
    assert!(fs::read_to_string(r.path().join("AGENTS.md")).unwrap().contains("<!-- slipway -->"));
}

#[test]
fn replacing_keeps_what_is_around_the_block() {
    let r = Repos::new();
    // Created when missing.
    replace_instructions(r.path(), "Old").unwrap();
    assert_eq!(fs::read_to_string(r.path().join("CLAUDE.md")).unwrap(), "<!-- slipway -->\nOld\n<!-- /slipway -->\n");

    r.write("CLAUDE.md", "A\r\n\r\n<!-- slipway -->\nOld\n<!-- /slipway -->\r\nB\n");
    replace_instructions(r.path(), "New\n\n").unwrap();
    assert_eq!(fs::read_to_string(r.path().join("CLAUDE.md")).unwrap(), "A\r\n\r\n<!-- slipway -->\nNew\n<!-- /slipway -->\nB\n");

    // A block from before end markers runs to the end of the file.
    r.write("CLAUDE.md", "A\n\n<!-- slipway -->\n## Backlog\n\nOld rules\n");
    replace_instructions(r.path(), "New").unwrap();
    assert_eq!(fs::read_to_string(r.path().join("CLAUDE.md")).unwrap(), "A\n\n<!-- slipway -->\nNew\n<!-- /slipway -->\n");
}

#[cfg(unix)]
#[test]
fn replacing_keeps_a_symlinked_claude_md() {
    let r = Repos::new();
    r.write("AGENTS.md", "Rules\n\n<!-- slipway -->\nOld\n");
    std::os::unix::fs::symlink("AGENTS.md", r.path().join("CLAUDE.md")).unwrap();
    replace_instructions(r.path(), "New").unwrap();
    assert!(fs::symlink_metadata(r.path().join("CLAUDE.md")).unwrap().file_type().is_symlink());
    assert_eq!(fs::read_to_string(r.path().join("AGENTS.md")).unwrap(), "Rules\n\n<!-- slipway -->\nNew\n<!-- /slipway -->\n");
}

#[test]
fn instructions_must_be_non_empty_and_without_markers() {
    assert!(check_instructions(DEFAULT_INSTRUCTIONS).is_ok());
    assert!(check_instructions(" \n").is_err());
    assert!(check_instructions("A\n<!-- /slipway -->\nB").is_err());
}

#[test]
fn markers_count_only_at_the_start_of_a_line() {
    let r = Repos::new();
    let before = "The block starts with `<!-- slipway -->`.\n\nKeep me\n\n";
    r.write("CLAUDE.md", &format!("{before}<!-- slipway -->\nOld `<!-- /slipway -->`\n<!-- /slipway -->\nAfter\n"));
    replace_instructions(r.path(), "New").unwrap();
    assert_eq!(fs::read_to_string(r.path().join("CLAUDE.md")).unwrap(), format!("{before}<!-- slipway -->\nNew\n<!-- /slipway -->\nAfter\n"));

    let other = Repos::new();
    other.write("CLAUDE.md", "Mentions `<!-- slipway -->`.\n");
    add_instructions(other.path(), "New").unwrap();
    assert!(fs::read_to_string(other.path().join("CLAUDE.md")).unwrap().ends_with("\n\n<!-- slipway -->\nNew\n<!-- /slipway -->\n"));
}

#[test]
fn agents_are_added_with_their_names() {
    let r = Repos::new();
    add_agents(r.path()).unwrap();
    for (file, content) in AGENTS {
        assert_eq!(fs::read_to_string(r.path().join(".claude/agents").join(file)).unwrap(), content);
        let stem = file.strip_suffix(".md").unwrap();
        assert!(content.contains(&format!("\nname: {stem}\n")), "{file}");
    }
}

#[test]
fn agents_keep_an_existing_file_and_add_the_missing_ones() {
    let r = Repos::new();
    let edited = r.write(".claude/agents/slipway-reviewer.md", "edited\r\n");
    add_agents(r.path()).unwrap();
    assert_eq!(fs::read(&edited).unwrap(), b"edited\r\n");
    assert_eq!(fs::read_dir(r.path().join(".claude/agents")).unwrap().count(), AGENTS.len());
}
