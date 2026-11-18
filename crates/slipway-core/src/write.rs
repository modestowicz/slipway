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

/// Default backlog instructions for Claude Code, without the markers. Not feature-specific, so features merging
/// into main add the same block.
pub const DEFAULT_INSTRUCTIONS: &str = "## Backlog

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

### Planning

When asked to create a plan, write it in the backlog:

- `meta.md`: keep the `# Name` heading and the feature description already in it unchanged, as reference. Add only the decisions made while planning and the questions the user must answer before implementation starts, if any.
- Phase files: one per phase, with all of its implementation details.

Commit `meta.md` and the phase files when the plan is written and all questions answered.

### Implementing

When asked to start implementation, implement the phases that are not `done`, in number order, one at a time. A `blocked` phase stops implementation until the user unblocks it.

Implement every phase with these steps, also one you are asked to implement directly:

1. Set its status to `inprogress`. Note the current usage of the plan's 5-hour window: `rate_limits.five_hour.used_percentage` in `${CLAUDE_CONFIG_DIR:-$HOME/.claude}/statusline-input.json`, if that file exists.
2. Implement it. Keep checking the 5-hour window usage: if the phase has used more than 25% of the window, block it. A changed `rate_limits.five_hour.resets_at` means the window was reset: add the usage from the start to the last reading before the reset.
3. Document the result in the phase file, under `## Result`.
4. Have another agent review the changes, with the default review skill if there is one.
5. Verify each reported item and fix the ones you agree with. Add a `## Review` table to the phase file, one row per item:

   | Reported | Fixed |
   |---|---|
   | What was reported | Yes, or No: why |

6. Set its status to `done` and commit the phase's changes with it.

To block a phase (a problem you cannot fix, user input needed, or the usage limit): set its status to `blocked`, document the reason in the phase file under `## Blocked`, and stop implementation.

When all phases are `done`, check all changes in this worktree against `main` (`git diff main...HEAD`) for packages or code that could do harm when run on the host machine, outside a container: new dependencies, install or build scripts, network access, file access outside the project. Add each finding to `meta.md` as a line starting with `WARNING:`.
";

/// Instructions the app can write as a block: not empty, and without the markers, which would split the block.
pub fn check_instructions(text: &str) -> Result<(), String> {
    if text.trim().is_empty() {
        return Err("the instructions are empty".to_string());
    }
    if text.contains(MARKER) || text.contains(END_MARKER) {
        return Err(format!("the instructions must not contain {MARKER} or {END_MARKER}"));
    }
    Ok(())
}

fn block(text: &str) -> String {
    format!("{MARKER}\n{}\n{END_MARKER}\n", text.trim_end())
}

/// The first `marker` at the start of a line, so a mention of it in prose or a code span does not count.
fn find(haystack: &[u8], marker: &str) -> Option<usize> {
    haystack.windows(marker.len()).enumerate().position(|(i, w)| w == marker.as_bytes() && (i == 0 || haystack[i - 1] == b'\n'))
}

fn read_claude_md(worktree: &Path) -> Result<(PathBuf, Vec<u8>), String> {
    let path = worktree.join("CLAUDE.md");
    match fs::read(&path) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok((path, Vec::new())),
        r => r.map(|c| (path.clone(), c)).map_err(|e| format!("{}: {e}", path.display())),
    }
}

/// Appends the backlog instructions `text` to `CLAUDE.md` in `worktree`, creating it if missing. Does nothing if a
/// block is there. Appends in place, not with `write_atomic`: a symlinked `CLAUDE.md` stays a link, and an edit
/// made meanwhile is kept.
pub fn add_instructions(worktree: &Path, text: &str) -> Result<(), String> {
    let (path, content) = read_claude_md(worktree)?;
    if find(&content, MARKER).is_some() {
        return Ok(());
    }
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
        .open(&path)
        .and_then(|mut f| f.write_all(format!("{sep}{}", block(text)).as_bytes()))
        .map_err(|e| format!("{}: {e}", path.display()))
}

/// Replaces the backlog instructions block in `CLAUDE.md` in `worktree` with `text`, or adds it if missing.
/// The block runs to its end marker, or to the end of the file for a block added before end markers existed.
pub fn replace_instructions(worktree: &Path, text: &str) -> Result<(), String> {
    let (path, content) = read_claude_md(worktree)?;
    let Some(start) = find(&content, MARKER) else { return add_instructions(worktree, text) };
    let end = match find(&content[start..], END_MARKER) {
        None => content.len(),
        Some(i) => {
            let e = start + i + END_MARKER.len();
            e + [&b"\r\n"[..], b"\n"].iter().find(|nl| content[e..].starts_with(nl)).map_or(0, |nl| nl.len())
        }
    };
    let new = [&content[..start], block(text).as_bytes(), &content[end..]].concat();
    if new == content {
        return Ok(());
    }
    // Written to the link's target, so a symlinked `CLAUDE.md` stays a link.
    let target = fs::canonicalize(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    write_atomic(&target, &new).map_err(|e| format!("{}: {e}", path.display()))
}
