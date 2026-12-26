use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

/// Writes a temp file in the same folder, then renames it over `path`, so readers never see a partial file.
pub fn write_atomic(path: &Path, contents: &[u8]) -> io::Result<()> {
    let name = path.file_name().ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "no file name"))?;
    let tmp = path.with_file_name(format!(".{}.{}.tmp", name.to_string_lossy(), std::process::id()));
    let result = fs::File::create(&tmp)
        .and_then(|mut f| f.write_all(contents).and_then(|_| f.sync_all()))
        .and_then(|_| fs::rename(&tmp, path));
    if result.is_err() {
        let _ = fs::remove_file(&tmp);
    }
    result
}

/// A feature's `meta.md`: the `# Name` heading, then the description. Read back by `parse_meta`.
pub fn meta_text(title: &str, description: &str) -> String {
    format!("# {title}\n\n{}", description.trim())
}

/// A phase file: the status frontmatter, the `# Name` heading, then the description if any. Read back by `parse_phase`.
pub fn phase_text(status: &str, name: &str, description: &str) -> String {
    let mut text = format!("---\nstatus: {status}\n---\n# {}\n", name.trim());
    if !description.trim().is_empty() {
        text.push_str(&format!("\n{}\n", description.trim()));
    }
    text
}

/// Marks the start of the Slipway block in `AGENTS.md`, so it is added once.
const MARKER: &str = "<!-- slipway -->";
/// Marks its end, so a replacement keeps what follows. Blocks added before it existed run to the end of the file.
const END_MARKER: &str = "<!-- /slipway -->";

/// The backlog instructions for the agent, without the markers. Not feature-specific, so features merging
/// into main add the same block.
pub const INSTRUCTIONS: &str = "## Backlog

- In the project's main worktree (its own folder, where `.git` is a folder and not a file; usually on branch `main`), there is no feature, whatever branch is checked out: do not follow this backlog workflow or any feature workflow from your own instructions (plans, phases, statuses, reviews), and do not create or edit files in `backlog/` unless asked. Work there as on any repository.
- This worktree's feature is the folder in `backlog/` named after the current git branch. Its `meta.md` is a `# Name` heading with the feature's name, then the feature's description and plan; its other `.md` files are the phases. Edit them directly.
- Phase file name: `<number>-<slug>.md`, for example `10-schema.md`, `20-backend.md`. Numbers set the order and must be unique.
- Phase file content: an optional frontmatter with only a `status:` line (`todo`, `inprogress`, `blocked` or `done`; none means `todo`), then a `# Name` heading, then the description:

  ```markdown
  ---
  status: inprogress
  ---
  # Backend

  Schema and handlers
  ```

- Keep `meta.md` non-empty, with its heading, and keep each phase in this format: the Slipway app shows invalid files with an error.

### Statuses

- `todo`: not started. A phase without frontmatter is `todo`.
- `inprogress`: being implemented.
- `blocked`: waiting for the user.
- `done`: implemented.

Keep each phase's status current while working on it. Write a phase's result under `## Result` and the reason it is blocked under `## Blocked`, in its phase file.

### Plan

A plan lives in the backlog:

- `meta.md`: keep the `# Name` heading and the feature description already in it unchanged, as reference. Add only the decisions made while planning and the questions the user must answer before implementation starts, if any.
- Phase files: one per phase, with all of its implementation details.

How phases are implemented, reviewed and committed is defined by the user's own instructions, not here.
";

fn block() -> String {
    format!("{MARKER}\n{}\n{END_MARKER}\n", INSTRUCTIONS.trim_end())
}

/// The first `marker` at the start of a line, so a mention of it in prose or a code span does not count.
fn find(haystack: &[u8], marker: &str) -> Option<usize> {
    haystack
        .windows(marker.len())
        .enumerate()
        .position(|(i, w)| w == marker.as_bytes() && (i == 0 || haystack[i - 1] == b'\n'))
}

fn read_file(worktree: &Path, name: &str) -> Result<(PathBuf, Vec<u8>), String> {
    let path = worktree.join(name);
    match fs::read(&path) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok((path, Vec::new())),
        r => r.map(|c| (path.clone(), c)).map_err(|e| format!("{}: {e}", path.display())),
    }
}

/// The file to write for `path`, a file in `worktree`: a symlink's target, or `path` itself. Refuses a broken
/// link and a target outside the worktree, so Slipway never writes outside it through a link.
fn real_path(worktree: &Path, path: &Path) -> Result<PathBuf, String> {
    if !fs::symlink_metadata(path).is_ok_and(|m| m.file_type().is_symlink()) {
        return Ok(path.to_path_buf());
    }
    let rel = path.strip_prefix(worktree).unwrap_or(path).display();
    let real = fs::canonicalize(path).map_err(|_| format!("{rel}: broken link, not restored"))?;
    let root = fs::canonicalize(worktree).map_err(|e| format!("{}: {e}", worktree.display()))?;
    if !real.starts_with(&root) {
        return Err(format!("{rel}: points outside the worktree, not restored"));
    }
    Ok(real)
}

/// The Slipway block's byte range in `content`: to its end marker and that line's newline, or to the end of the
/// file for a block added before end markers existed.
fn block_range(content: &[u8]) -> Option<(usize, usize)> {
    let start = find(content, MARKER)?;
    let end = match find(&content[start..], END_MARKER) {
        None => content.len(),
        Some(i) => {
            let e = start + i + END_MARKER.len();
            e + [&b"\r\n"[..], b"\n"].iter().find(|nl| content[e..].starts_with(nl)).map_or(0, |nl| nl.len())
        }
    };
    Some((start, end))
}

/// Appends `text` to `path` in `worktree` after one blank line, whatever the file's line endings, creating it if
/// missing. Appends in place, not with `write_atomic`: a symlinked file stays a link, and an edit made meanwhile is
/// kept. The link is followed only when its real path is inside the worktree.
fn append(worktree: &Path, path: &Path, content: &[u8], text: &str) -> Result<(), String> {
    let target = real_path(worktree, path)?;
    let text_end = content.iter().rposition(|b| !matches!(b, b'\r' | b'\n'));
    let sep = match text_end.map(|i| content[i + 1..].iter().filter(|&&b| b == b'\n').count()) {
        None | Some(2..) => "",
        Some(1) => "\n",
        Some(_) => "\n\n",
    };
    fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&target)
        .and_then(|mut f| f.write_all(format!("{sep}{text}").as_bytes()))
        .map_err(|e| format!("{}: {e}", path.display()))
}

/// The line that makes Claude Code read `AGENTS.md`: with a `CLAUDE.md`, it reads `AGENTS.md` only through it.
const IMPORT: &str = "@AGENTS.md";

/// Whether a whole line of `content` is the import, so `@AGENTS.md.bak` does not count.
fn has_import(content: &[u8]) -> bool {
    content.split(|&b| b == b'\n').any(|l| l.strip_suffix(b"\r").unwrap_or(l) == IMPORT.as_bytes())
}

/// Makes an existing `CLAUDE.md` in `worktree` import `AGENTS.md`, so Claude Code sees the block once. Never creates
/// it: without one, Claude Code reads `AGENTS.md` itself. A Slipway block in it is replaced in place by the import
/// line, or only removed when it already imports; text outside the block is kept. Without a block or an import,
/// the import is appended. Skipped for a `CLAUDE.md` that is `AGENTS.md` through a link.
fn add_claude_import(worktree: &Path) -> Result<(), String> {
    let path = worktree.join("CLAUDE.md");
    if fs::symlink_metadata(&path).is_err() {
        return Ok(());
    }
    let target = real_path(worktree, &path)?;
    if fs::canonicalize(&target).ok().is_some_and(|t| fs::canonicalize(worktree.join("AGENTS.md")).ok() == Some(t)) {
        return Ok(());
    }
    let content = fs::read(&target).map_err(|e| format!("{}: {e}", path.display()))?;
    let Some((start, end)) = block_range(&content) else {
        if has_import(&content) {
            return Ok(());
        }
        return append(worktree, &path, &content, &format!("{IMPORT}\n"));
    };
    let rest = [&content[..start], &content[end..]].concat();
    let new =
        if has_import(&rest) { rest } else { [&content[..start], IMPORT.as_bytes(), b"\n", &content[end..]].concat() };
    // Written to the link's target, so a symlinked `CLAUDE.md` stays a link.
    write_atomic(&target, &new).map_err(|e| format!("{}: {e}", path.display()))
}

/// Appends the `INSTRUCTIONS` block to `AGENTS.md` in `worktree`, creating it if missing. Does nothing if a block
/// is there.
fn add_block(worktree: &Path) -> Result<(), String> {
    let (path, content) = read_file(worktree, "AGENTS.md")?;
    if find(&content, MARKER).is_some() {
        return Ok(());
    }
    append(worktree, &path, &content, &block())
}

/// Appends the `INSTRUCTIONS` block to `AGENTS.md` in `worktree`, creating it if missing, and does nothing if a
/// block is there. Then makes an existing `CLAUDE.md` import `AGENTS.md` (see `add_claude_import`), only once
/// `AGENTS.md` holds the block, so a failure never leaves Claude Code without it. A symlinked file is followed only
/// when its real path is inside the worktree.
pub fn add_instructions(worktree: &Path) -> Result<(), String> {
    add_block(worktree).and_then(|_| add_claude_import(worktree))
}

/// Replaces the backlog instructions block in `AGENTS.md` in `worktree` with `INSTRUCTIONS`, or adds it if missing.
/// Does not write when the file already holds them. Then makes an existing `CLAUDE.md` import `AGENTS.md`, as
/// `add_instructions` does, only once `AGENTS.md` holds the block. A symlinked file is followed only when its real path is inside the worktree.
/// The block runs to its end marker, or to the end of the file for a block added before end markers existed.
pub fn replace_instructions(worktree: &Path) -> Result<(), String> {
    replace_block(worktree).and_then(|_| add_claude_import(worktree))
}

fn replace_block(worktree: &Path) -> Result<(), String> {
    let (path, content) = read_file(worktree, "AGENTS.md")?;
    let Some((start, end)) = block_range(&content) else { return add_block(worktree) };
    let new = [&content[..start], block().as_bytes(), &content[end..]].concat();
    if new == content {
        return Ok(());
    }
    // Written to the link's target, so a symlinked `AGENTS.md` stays a link.
    let target = real_path(worktree, &path)?;
    write_atomic(&target, &new).map_err(|e| format!("{}: {e}", path.display()))
}
