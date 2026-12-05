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

### Agents

This session is the orchestrator: only it plans, edits the backlog, commits, talks to the user and runs subagents. Subagents cannot run subagents and never ask the user. The agents are in `.claude/agents/`:

- `slipway-developer` implements one phase and answers its review. Input: the phase file path, plus answers, context or the reviewer's table. Output: status, changed files, tests, notes, and a `Where | What | Verdict | Why` table for a review.
- `slipway-reviewer` reviews one diff. Input: the command that prints it and the phase file path. Output: a `Where | What | Why` table.
- `slipway-copywriter` writes and translates user-facing text. Input: a brief. Output: the texts.
- `slipway-designer` draws 3 SVG proposals. Input: the criteria and an output folder. Output: the file paths.
- `slipway-security` checks the feature's diff for harm to the host machine. Input: the diff command. Output: a `Where | Risk | Why` table.

A subagent reading this: skip this `## Backlog` section and follow your own instructions.

Keep context small, yours and the subagents':

- Give a subagent only its input: paths, not file contents or conversation history.
- Resume a subagent (`SendMessage` with its ID) when its context helps the next step: the developer for answers and fixes in its phase, the designer for the next round. Start a new developer and reviewer for each phase.
- Answer subagent questions yourself from the plan and the code. Only a decision about the plan itself goes to the user: block the phase for it.
- Use the caveman and ponytail skills when they are installed.

### Planning

When asked to create a plan, write it in the backlog:

- `meta.md`: keep the `# Name` heading and the feature description already in it unchanged, as reference. Add only the decisions made while planning and the questions the user must answer before implementation starts, if any.
- Phase files: one per phase, each small enough for one developer run. A phase holds all the developer needs, so it does not explore: the goal, the files and functions to change, the steps and the tests to run.
- A phase that needs new user-facing text gets a `## Copy` section with the brief; one that needs an icon or image gets a `## Design` section with the criteria and the target path.
- The last phase is the security check, numbered above all others (for example `90-security.md`), with the description: Run `slipway-security` on `git diff main...HEAD`. Number phases added later below it.

For broad code searches while planning, use the built-in Explore agent. Ask the user only about the plan's decisions. Commit `meta.md` and the phase files when the plan is written and all questions answered.

### Implementing

When asked to start implementation, implement the phases that are not `done`, in number order, one at a time. A `blocked` phase stops implementation until the user unblocks it.

Implement every phase with these steps, also one you are asked to implement directly:

1. Set its status to `inprogress`.
2. `## Copy`: run `slipway-copywriter` with the brief, check the texts and add them to the section. `## Design`: run `slipway-designer` with the criteria and `backlog/<feature>/design/` as the folder. Look at the proposals (convert them to PNG to view them, if a converter such as `rsvg-convert` is installed). Pick one, or resume the designer with updated criteria, for at most 3 rounds. Copy the chosen file to the target path, delete `design/`, and note the choice in the section.
3. Run `slipway-developer` with the phase file path. Answer its questions by resuming it.
4. When it is done, stage all changes (`git add -A`) and run `slipway-reviewer` with `git diff --cached -- . ':!backlog'` and the phase file path.
5. Unless the reviewer reports `No findings.`, resume the developer with the reviewer's table. It alone confirms or rejects each finding, fixes the confirmed ones, and replies with a `Where | What | Verdict | Why` table (`fixed` or `rejected`, with what was changed or the grounds). Do not check its verdicts and do not run another review.
6. Document the result in the phase file under `## Result`, from the developer's report. Add a `## Review` table: the developer's table, copied unchanged:

   | Where | What | Verdict | Why |
   |---|---|---|---|
   | `path:line` | What was reported | fixed or rejected | What was changed, or the grounds |

7. Set its status to `done`, stage all changes (`git add -A`) and commit them.

In the security phase, steps 2 to 5 are: run `slipway-security` with `git diff main...HEAD`, verify each finding, and add each confirmed one to `meta.md` as a line starting with `WARNING:`. Document the findings and your verdicts under `## Result`. When all phases are `done` and the plan has no security phase, run this check before you finish.

To block a phase (a problem you cannot fix, or a decision only the user can make): set its status to `blocked`, document the reason in the phase file under `## Blocked`, and stop implementation.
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

/// The subagent files Slipway adds to `.claude/agents/`: file name and content. The repo's own agents are the defaults.
pub const AGENTS: [(&str, &str); 5] = [
    ("slipway-developer.md", include_str!("../../../.claude/agents/slipway-developer.md")),
    ("slipway-reviewer.md", include_str!("../../../.claude/agents/slipway-reviewer.md")),
    ("slipway-copywriter.md", include_str!("../../../.claude/agents/slipway-copywriter.md")),
    ("slipway-designer.md", include_str!("../../../.claude/agents/slipway-designer.md")),
    ("slipway-security.md", include_str!("../../../.claude/agents/slipway-security.md")),
];

/// Writes each of `AGENTS` missing from `.claude/agents/` in `worktree`. Never replaces a file, a symlink included.
pub fn add_agents(worktree: &Path) -> Result<(), String> {
    let dir = worktree.join(".claude").join("agents");
    fs::create_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    for (name, content) in AGENTS {
        let path = dir.join(name);
        let mut file = match fs::OpenOptions::new().write(true).create_new(true).open(&path) {
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
            r => r.map_err(|e| format!("{}: {e}", path.display()))?,
        };
        // A partial file would be kept by the next call, so it is removed.
        if let Err(e) = file.write_all(content.as_bytes()) {
            let _ = fs::remove_file(&path);
            return Err(format!("{}: {e}", path.display()));
        }
    }
    Ok(())
}
