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

/// Marks the start of the Slipway block in `CLAUDE.md`, so it is added once.
const MARKER: &str = "<!-- slipway -->";
/// Marks its end, so a replacement keeps what follows. Blocks added before it existed run to the end of the file.
const END_MARKER: &str = "<!-- /slipway -->";

/// The backlog instructions for Claude Code, without the markers. Not feature-specific, so features merging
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

fn read_claude_md(worktree: &Path) -> Result<(PathBuf, Vec<u8>), String> {
    let path = worktree.join("CLAUDE.md");
    match fs::read(&path) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok((path, Vec::new())),
        r => r.map(|c| (path.clone(), c)).map_err(|e| format!("{}: {e}", path.display())),
    }
}

/// The file to write for `path`, `CLAUDE.md` in `worktree`: a symlink's target, or `path` itself. Refuses a broken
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

/// Appends the `INSTRUCTIONS` block to `CLAUDE.md` in `worktree`, creating it if missing. Does nothing if a
/// block is there. Appends in place, not with `write_atomic`: a symlinked `CLAUDE.md` stays a link, and an edit
/// made meanwhile is kept. The link is followed only when its real path is inside the worktree.
pub fn add_instructions(worktree: &Path) -> Result<(), String> {
    let (path, content) = read_claude_md(worktree)?;
    if find(&content, MARKER).is_some() {
        return Ok(());
    }
    let target = real_path(worktree, &path)?;
    // One blank line before the block, whatever the file's line endings.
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
        .and_then(|mut f| f.write_all(format!("{sep}{}", block()).as_bytes()))
        .map_err(|e| format!("{}: {e}", path.display()))
}

/// Replaces the backlog instructions block in `CLAUDE.md` in `worktree` with `INSTRUCTIONS`, or adds it if missing.
/// Does not write when the file already holds them. A symlinked `CLAUDE.md` is followed only when its real path
/// is inside the worktree.
/// The block runs to its end marker, or to the end of the file for a block added before end markers existed.
pub fn replace_instructions(worktree: &Path) -> Result<(), String> {
    let (path, content) = read_claude_md(worktree)?;
    let Some(start) = find(&content, MARKER) else { return add_instructions(worktree) };
    let end = match find(&content[start..], END_MARKER) {
        None => content.len(),
        Some(i) => {
            let e = start + i + END_MARKER.len();
            e + [&b"\r\n"[..], b"\n"].iter().find(|nl| content[e..].starts_with(nl)).map_or(0, |nl| nl.len())
        }
    };
    let new = [&content[..start], block().as_bytes(), &content[end..]].concat();
    if new == content {
        return Ok(());
    }
    // Written to the link's target, so a symlinked `CLAUDE.md` stays a link.
    let target = real_path(worktree, &path)?;
    write_atomic(&target, &new).map_err(|e| format!("{}: {e}", path.display()))
}
