mod common;

use std::fs;

use common::Repos;
use slipway_core::{AGENTS, INSTRUCTIONS, add_agents, add_instructions, replace_agents, replace_instructions, write_atomic};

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
    assert!(created.ends_with("and stop implementation.\n<!-- /slipway -->\n"));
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
    assert_eq!(fs::read_to_string(other.path().join("CLAUDE.md")).unwrap(), format!("Mentions `<!-- slipway -->`.\n\n{}", block()));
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

#[test]
fn agents_are_replaced() {
    let r = Repos::new();
    r.write(".claude/agents/slipway-reviewer.md", "edited\n");
    let other = r.write(".claude/agents/other.md", "mine\n");
    replace_agents(r.path()).unwrap();
    for (file, content) in AGENTS {
        assert_eq!(fs::read_to_string(r.path().join(".claude/agents").join(file)).unwrap(), content);
    }
    assert_eq!(fs::read_to_string(&other).unwrap(), "mine\n");
}

#[cfg(unix)]
#[test]
fn replacing_agents_keeps_a_symlinked_file() {
    let r = Repos::new();
    let target = r.write("shared/developer.md", "edited\n");
    fs::create_dir_all(r.path().join(".claude/agents")).unwrap();
    let link = r.path().join(".claude/agents/slipway-developer.md");
    std::os::unix::fs::symlink(&target, &link).unwrap();
    replace_agents(r.path()).unwrap();
    assert!(fs::symlink_metadata(&link).unwrap().file_type().is_symlink());
    assert_eq!(fs::read_to_string(&target).unwrap(), AGENTS[0].1);
}

#[cfg(unix)]
#[test]
fn replace_agents_refuses_a_link_outside_the_worktree() {
    let r = Repos::new();
    let outside = Repos::new();
    let target = outside.write("developer.md", "edited\n");
    fs::create_dir_all(r.path().join(".claude/agents")).unwrap();
    std::os::unix::fs::symlink(&target, r.path().join(".claude/agents/slipway-developer.md")).unwrap();
    let err = replace_agents(r.path()).unwrap_err();
    assert_eq!(err, ".claude/agents/slipway-developer.md: points outside the worktree, not restored");
    assert_eq!(fs::read_to_string(&target).unwrap(), "edited\n");
    for (file, content) in &AGENTS[1..] {
        assert_eq!(fs::read_to_string(r.path().join(".claude/agents").join(file)).unwrap(), *content);
    }
}

#[cfg(unix)]
#[test]
fn replace_agents_refuses_a_linked_folder_outside() {
    let r = Repos::new();
    let outside = Repos::new();
    fs::create_dir_all(r.path().join(".claude")).unwrap();
    std::os::unix::fs::symlink(outside.path(), r.path().join(".claude/agents")).unwrap();
    let err = replace_agents(r.path()).unwrap_err();
    assert!(err.contains("points outside the worktree"), "{err}");
    assert!(add_agents(r.path()).unwrap_err().contains("points outside the worktree"));
    assert_eq!(fs::read_dir(outside.path()).unwrap().count(), 0);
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

#[cfg(unix)]
#[test]
fn replace_agents_reports_every_refused_file() {
    let r = Repos::new();
    let outside = Repos::new();
    let target = outside.write("reviewer.md", "edited\n");
    fs::create_dir_all(r.path().join(".claude/agents")).unwrap();
    std::os::unix::fs::symlink("missing.md", r.path().join(".claude/agents/slipway-developer.md")).unwrap();
    std::os::unix::fs::symlink(&target, r.path().join(".claude/agents/slipway-reviewer.md")).unwrap();
    assert_eq!(
        replace_agents(r.path()).unwrap_err(),
        ".claude/agents/slipway-developer.md: broken link, not restored; .claude/agents/slipway-reviewer.md: points outside the worktree, not restored"
    );
    assert!(!r.path().join(".claude/agents/missing.md").exists());
    assert_eq!(fs::read_to_string(r.path().join(".claude/agents/slipway-copywriter.md")).unwrap(), AGENTS[2].1);
}

#[cfg(unix)]
#[test]
fn agents_refuse_a_linked_claude_folder_outside() {
    let r = Repos::new();
    let outside = Repos::new();
    std::os::unix::fs::symlink(outside.path(), r.path().join(".claude")).unwrap();
    assert_eq!(add_agents(r.path()).unwrap_err(), ".claude: points outside the worktree, not restored");
    assert_eq!(replace_agents(r.path()).unwrap_err(), ".claude: points outside the worktree, not restored");
    assert_eq!(fs::read_dir(outside.path()).unwrap().count(), 0);
}
