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

### Planning

When asked to create a plan, write it in the backlog:

- `meta.md`: keep the feature description already in it unchanged, as reference. Add only the decisions made while planning and the questions the user must answer before implementation starts, if any.
- Phase files: one per phase, with all of its implementation details.

### Implementing

When asked to start implementation, implement the phases that are not `done`, in number order, one at a time. A `blocked` phase stops implementation until the user unblocks it. Before each phase, compare its scope with the context left in this session: if it may not fit, have a subagent implement it with the same steps. A subagent that cannot start a reviewer stops after step 3, and the main session continues from step 4.

Implement every phase with these steps, also one you are asked to implement directly:

1. Set its status to `inprogress`. Note the current usage of the plan's 5-hour window: `rate_limits.five_hour.used_percentage` in `${CLAUDE_CONFIG_DIR:-$HOME/.claude}/statusline-input.json`, if that file exists.
2. Implement it. Keep checking the 5-hour window usage: if the phase has used more than 25% of the window, block it. A changed `rate_limits.five_hour.resets_at` means the window was reset: add the usage from the start to the last reading before the reset.
3. Document the result in the phase file, under `## Result`.
4. Have another agent review the changes, with the default review skill if there is one.
5. Verify each reported item and fix the ones you confirm. Add a `## Review` table to the phase file, one row per item:

   | Reported | Fixed |
   |---|---|
   | What was reported | Yes, or No: why |

6. Set its status to `done` and commit the phase's changes with it.

To block a phase (a problem you cannot fix, user input needed, or the usage limit): set its status to `blocked`, document the reason in the phase file under `## Blocked`, and stop implementation.

When all phases are `done`, check all changes in this worktree against `main` (`git diff main...HEAD`) for packages or code that could do harm when run on the host machine, outside a container: new dependencies, install or build scripts, network access, file access outside the project. Add each finding to `meta.md` as a line starting with `WARNING:`.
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
