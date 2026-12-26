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

fn read(r: &Repos, name: &str) -> String {
    fs::read_to_string(r.path().join(name)).unwrap()
}

#[test]
fn instructions_are_added_once() {
    let r = Repos::new();
    add_instructions(r.path()).unwrap();
    let created = read(&r, "AGENTS.md");
    assert!(created.starts_with("<!-- slipway -->\n## Backlog"));
    assert!(created.ends_with("not here.\n<!-- /slipway -->\n"));
    assert!(INSTRUCTIONS.contains("In the project's main worktree"));
    // Claude Code reads `AGENTS.md` when there is no `CLAUDE.md`, so none is created.
    assert!(!r.path().join("CLAUDE.md").exists());
    assert!(!r.path().join("GEMINI.md").exists());
    add_instructions(r.path()).unwrap();
    assert_eq!(read(&r, "AGENTS.md"), created);

    let other = Repos::new();
    other.write("AGENTS.md", "# Project\nRules");
    add_instructions(other.path()).unwrap();
    assert_eq!(read(&other, "AGENTS.md"), format!("# Project\nRules\n\n{created}"));
}

#[test]
fn instructions_keep_bytes_and_line_endings_before_them() {
    for (before, sep) in [("\n\n", ""), ("A\r\n\r\n", ""), ("A\r\n", "\n"), ("A\n", "\n"), ("A", "\n\n")] {
        for name in ["AGENTS.md", "CLAUDE.md"] {
            let r = Repos::new();
            r.write(name, before);
            add_instructions(r.path()).unwrap();
            let after = read(&r, name);
            let text = if name == "AGENTS.md" { "<!-- slipway -->" } else { "@AGENTS.md\n" };
            assert!(after.starts_with(&format!("{before}{sep}{text}")), "{name} {before:?}: {after:?}");
        }
    }
    // Not UTF-8: appended to, not refused.
    let r = Repos::new();
    fs::write(r.path().join("AGENTS.md"), b"\xff\n").unwrap();
    fs::write(r.path().join("CLAUDE.md"), b"\xff\n").unwrap();
    add_instructions(r.path()).unwrap();
    assert!(fs::read(r.path().join("AGENTS.md")).unwrap().starts_with(b"\xff\n\n<!-- slipway -->"));
    assert_eq!(fs::read(r.path().join("CLAUDE.md")).unwrap(), b"\xff\n\n@AGENTS.md\n");
}

#[test]
fn an_existing_claude_md_imports_agents_md_once() {
    let r = Repos::new();
    r.write("CLAUDE.md", "# Rules\n");
    r.write("GEMINI.md", "# Gemini\n");
    add_instructions(r.path()).unwrap();
    assert_eq!(read(&r, "CLAUDE.md"), "# Rules\n\n@AGENTS.md\n");
    add_instructions(r.path()).unwrap();
    replace_instructions(r.path()).unwrap();
    assert_eq!(read(&r, "CLAUDE.md"), "# Rules\n\n@AGENTS.md\n");
    assert_eq!(read(&r, "GEMINI.md"), "# Gemini\n");
    assert_eq!(read(&r, "AGENTS.md"), block());

    let other = Repos::new();
    other.write("CLAUDE.md", "@AGENTS.md\n# Rules\n");
    replace_instructions(other.path()).unwrap();
    assert_eq!(read(&other, "CLAUDE.md"), "@AGENTS.md\n# Rules\n");
}

#[test]
fn an_old_block_in_claude_md_becomes_the_import() {
    let old = "<!-- slipway -->\nOld\n<!-- /slipway -->\n";
    let r = Repos::new();
    r.write("CLAUDE.md", &format!("A\n\n{old}B\n"));
    add_instructions(r.path()).unwrap();
    assert_eq!(read(&r, "CLAUDE.md"), "A\n\n@AGENTS.md\nB\n");
    replace_instructions(r.path()).unwrap();
    assert_eq!(read(&r, "CLAUDE.md"), "A\n\n@AGENTS.md\nB\n");
    // Claude Code sees the rules once, through the import.
    assert!(!read(&r, "CLAUDE.md").contains("<!-- slipway -->"));
    assert_eq!(read(&r, "AGENTS.md"), block());

    // Already imported: the block is only removed.
    let r = Repos::new();
    r.write("CLAUDE.md", &format!("@AGENTS.md\n\n{old}B\n"));
    replace_instructions(r.path()).unwrap();
    assert_eq!(read(&r, "CLAUDE.md"), "@AGENTS.md\n\nB\n");

    let r = Repos::new();
    r.write("CLAUDE.md", "A\r\n\r\n<!-- slipway -->\nOld\n<!-- /slipway -->\r\nB\r\n");
    replace_instructions(r.path()).unwrap();
    assert_eq!(read(&r, "CLAUDE.md"), "A\r\n\r\n@AGENTS.md\nB\r\n");

    // A block from before end markers runs to the end of the file.
    let r = Repos::new();
    r.write("CLAUDE.md", "A\n\n<!-- slipway -->\n## Backlog\n\nOld rules\n");
    replace_instructions(r.path()).unwrap();
    assert_eq!(read(&r, "CLAUDE.md"), "A\n\n@AGENTS.md\n");
}

#[cfg(unix)]
#[test]
fn a_symlinked_claude_md_stays_a_link() {
    let r = Repos::new();
    r.write("docs/rules.md", "A\n\n<!-- slipway -->\nOld\n<!-- /slipway -->\n");
    std::os::unix::fs::symlink("docs/rules.md", r.path().join("CLAUDE.md")).unwrap();
    replace_instructions(r.path()).unwrap();
    assert!(fs::symlink_metadata(r.path().join("CLAUDE.md")).unwrap().file_type().is_symlink());
    assert_eq!(read(&r, "docs/rules.md"), "A\n\n@AGENTS.md\n");

    // A link to `AGENTS.md` would import itself.
    let r = Repos::new();
    std::os::unix::fs::symlink("AGENTS.md", r.path().join("CLAUDE.md")).unwrap();
    add_instructions(r.path()).unwrap();
    replace_instructions(r.path()).unwrap();
    assert!(fs::symlink_metadata(r.path().join("CLAUDE.md")).unwrap().file_type().is_symlink());
    assert_eq!(read(&r, "AGENTS.md"), block());
}

#[cfg(unix)]
#[test]
fn instructions_keep_a_symlinked_agents_md() {
    let r = Repos::new();
    r.write("docs/agents.md", "Rules\n");
    std::os::unix::fs::symlink("docs/agents.md", r.path().join("AGENTS.md")).unwrap();
    add_instructions(r.path()).unwrap();
    assert!(fs::symlink_metadata(r.path().join("AGENTS.md")).unwrap().file_type().is_symlink());
    assert!(read(&r, "docs/agents.md").contains("<!-- slipway -->"));

    let r = Repos::new();
    r.write("docs/agents.md", "Rules\n\n<!-- slipway -->\nOld\n");
    std::os::unix::fs::symlink("docs/agents.md", r.path().join("AGENTS.md")).unwrap();
    replace_instructions(r.path()).unwrap();
    assert!(fs::symlink_metadata(r.path().join("AGENTS.md")).unwrap().file_type().is_symlink());
    assert_eq!(read(&r, "docs/agents.md"), format!("Rules\n\n{}", block()));
}

#[test]
fn replacing_keeps_what_is_around_the_block() {
    let r = Repos::new();
    // Created when missing.
    replace_instructions(r.path()).unwrap();
    assert_eq!(read(&r, "AGENTS.md"), block());

    r.write("AGENTS.md", "A\r\n\r\n<!-- slipway -->\nOld\n<!-- /slipway -->\r\nB\n");
    replace_instructions(r.path()).unwrap();
    assert_eq!(read(&r, "AGENTS.md"), format!("A\r\n\r\n{}B\n", block()));

    // A block from before end markers runs to the end of the file.
    r.write("AGENTS.md", "A\n\n<!-- slipway -->\n## Backlog\n\nOld rules\n");
    replace_instructions(r.path()).unwrap();
    assert_eq!(read(&r, "AGENTS.md"), format!("A\n\n{}", block()));
}

#[test]
fn markers_count_only_at_the_start_of_a_line() {
    let r = Repos::new();
    let before = "The block starts with `<!-- slipway -->`.\n\nKeep me\n\n";
    r.write("AGENTS.md", &format!("{before}<!-- slipway -->\nOld `<!-- /slipway -->`\n<!-- /slipway -->\nAfter\n"));
    replace_instructions(r.path()).unwrap();
    assert_eq!(read(&r, "AGENTS.md"), format!("{before}{}After\n", block()));

    let other = Repos::new();
    other.write("AGENTS.md", "Mentions `<!-- slipway -->`.\n");
    add_instructions(other.path()).unwrap();
    assert_eq!(read(&other, "AGENTS.md"), format!("Mentions `<!-- slipway -->`.\n\n{}", block()));
}

#[cfg(unix)]
#[test]
fn instructions_refuse_a_link_outside_the_worktree() {
    let r = Repos::new();
    let outside = Repos::new();
    let target = outside.write("AGENTS.md", "Rules\n");
    std::os::unix::fs::symlink(&target, r.path().join("AGENTS.md")).unwrap();
    let err = "AGENTS.md: points outside the worktree, not restored";
    assert_eq!(replace_instructions(r.path()).unwrap_err(), err);
    assert_eq!(add_instructions(r.path()).unwrap_err(), err);
    assert_eq!(fs::read_to_string(&target).unwrap(), "Rules\n");

    // `AGENTS.md` failed, so an old block stays in `CLAUDE.md` and Claude Code keeps it.
    let old = "# Rules\n<!-- slipway -->\nOld\n<!-- /slipway -->\n";
    r.write("CLAUDE.md", old);
    assert_eq!(add_instructions(r.path()).unwrap_err(), err);
    assert_eq!(replace_instructions(r.path()).unwrap_err(), err);
    assert_eq!(read(&r, "CLAUDE.md"), old);

    // A `CLAUDE.md` link outside is refused, and `AGENTS.md` still gets the block.
    let r = Repos::new();
    let target = outside.write("CLAUDE.md", "Rules\n");
    std::os::unix::fs::symlink(&target, r.path().join("CLAUDE.md")).unwrap();
    let err = "CLAUDE.md: points outside the worktree, not restored";
    assert_eq!(add_instructions(r.path()).unwrap_err(), err);
    assert_eq!(replace_instructions(r.path()).unwrap_err(), err);
    assert_eq!(fs::read_to_string(&target).unwrap(), "Rules\n");
    assert_eq!(read(&r, "AGENTS.md"), block());
}

#[cfg(unix)]
#[test]
fn add_instructions_refuses_a_broken_link() {
    let r = Repos::new();
    std::os::unix::fs::symlink("missing.md", r.path().join("AGENTS.md")).unwrap();
    assert_eq!(add_instructions(r.path()).unwrap_err(), "AGENTS.md: broken link, not restored");
    assert!(!r.path().join("missing.md").exists());

    let r = Repos::new();
    std::os::unix::fs::symlink("missing.md", r.path().join("CLAUDE.md")).unwrap();
    assert_eq!(add_instructions(r.path()).unwrap_err(), "CLAUDE.md: broken link, not restored");
    assert!(!r.path().join("missing.md").exists());
}

#[test]
fn only_a_whole_import_line_counts() {
    let r = Repos::new();
    r.write("CLAUDE.md", "@AGENTS.md.local\n<!-- slipway -->\nOld\n<!-- /slipway -->\n");
    add_instructions(r.path()).unwrap();
    assert_eq!(read(&r, "CLAUDE.md"), "@AGENTS.md.local\n@AGENTS.md\n");

    let r = Repos::new();
    r.write("CLAUDE.md", "@AGENTS.mdx\n");
    add_instructions(r.path()).unwrap();
    assert_eq!(read(&r, "CLAUDE.md"), "@AGENTS.mdx\n\n@AGENTS.md\n");

    // A CRLF import line, and one at the end of the file without a newline, count.
    for text in ["# Rules\r\n@AGENTS.md\r\n", "# Rules\n@AGENTS.md"] {
        let r = Repos::new();
        r.write("CLAUDE.md", text);
        add_instructions(r.path()).unwrap();
        assert_eq!(read(&r, "CLAUDE.md"), text);
    }
}

#[test]
fn phase_text_round_trips() {
    for description in ["", "Schema\n\nand handlers"] {
        let p = slipway_core::parse_phase("10-backend.md", &slipway_core::phase_text("done", "Backend", description));
        assert_eq!(p.error, None);
        assert_eq!((p.name.as_str(), p.status.as_str(), p.description.as_str()), ("Backend", "done", description));
    }
}
