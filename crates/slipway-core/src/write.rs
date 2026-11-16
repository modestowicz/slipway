use std::fs;
use std::io::{self, Write};
use std::path::Path;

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

/// Marks the Slipway block in `CLAUDE.md`, so it is added once.
const MARKER: &str = "<!-- slipway -->";

/// Backlog instructions for Claude Code. Not feature-specific, so features merging into main add the same block.
const INSTRUCTIONS: &str = "<!-- slipway -->
## Backlog

- This worktree's feature is the folder in `backlog/` named after the current git branch. Its `meta.md` is the feature's description and plan; its other `.md` files are the phases. Edit them directly.
- Phase file name: `<number>-<slug>.md`, for example `10-schema.md`, `20-backend.md`. Numbers set the order and must be unique.
- Phase file content: an optional frontmatter with only a `status:` line (`todo`, `inprogress`, `blocked` or `done`; none means `todo`), then a `# Name` heading, then the description:

  ```markdown
  ---
  status: inprogress
  ---
  # Backend

  Schema and handlers
  ```

- Keep `meta.md` non-empty and keep each phase in this format: the Slipway app shows invalid files with an error.
- Set a phase to `inprogress` when you start it and to `done` in the same commit as the code that completes it.
";

/// Appends the backlog instructions to `CLAUDE.md` in `worktree`, creating it if missing. Does nothing if they are there.
/// Appends in place, not with `write_atomic`: a symlinked `CLAUDE.md` stays a link, and an edit made meanwhile is kept.
pub fn add_instructions(worktree: &Path) -> Result<(), String> {
    let path = worktree.join("CLAUDE.md");
    let content = match fs::read(&path) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => Vec::new(),
        r => r.map_err(|e| format!("{}: {e}", path.display()))?,
    };
    if content.windows(MARKER.len()).any(|w| w == MARKER.as_bytes()) {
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
        .and_then(|mut f| f.write_all(format!("{sep}{INSTRUCTIONS}").as_bytes()))
        .map_err(|e| format!("{}: {e}", path.display()))
}
