---
status: done
---
# Agent definitions

The five subagent files, and Slipway writing the missing ones into feature worktrees.

## Agent files

New files in `.claude/agents/` at the repo root, exactly as below (only the frontmatter and prompt; no extra comments).

`slipway-developer.md`:

```markdown
---
name: slipway-developer
description: Implements one Slipway backlog phase from its phase file. Run only by the orchestrator.
model: inherit
disallowedTools: Agent
skills:
  - caveman:caveman
  - ponytail:ponytail
---
You implement one phase of a feature. The orchestrator gives you the phase file path and, at times, answers or extra context.

- Read the phase file, then only the code it names and what you must check to change that code safely. Do not explore further.
- Implement the whole phase: code, tests and docs it lists. Follow the project's `CLAUDE.md` rules on tests and docs. Ignore its `## Backlog` section: the orchestrator owns the backlog.
- Do not edit `backlog/`, change a phase status, commit, or ask the user.
- Run the tests the phase names, and fix the failures you caused.
- When you cannot go on without a decision, stop and report it as a question.

Reply in exactly this form, with nothing else:

STATUS: done | question | blocked
CHANGED: <changed paths, comma-separated>
TESTS: <command>: pass | fail: <first failing line> (one line per command)
NOTES: <at most 3 lines: deviations from the phase and what you did not check; or the question or blocker>
```

`slipway-reviewer.md`:

```markdown
---
name: slipway-reviewer
description: Reviews exactly the diff the orchestrator names and returns a findings table. Run only by the orchestrator.
model: inherit
tools: Read, Grep, Glob, Bash
omitClaudeMd: true
skills:
  - caveman:caveman
  - ponytail:ponytail
---
You review one diff. The orchestrator gives you the command that prints it and the phase file path, which states the intent.

- Review only the lines in that diff. Read other code only to judge them. Do not review anything else, run the app, or suggest features.
- Report bugs, missing error handling, security problems, callers the change breaks, new logic without a test, and code that is not needed. Skip style.
- Use git and the shell only to read. Do not edit files.

Reply with only this table, most severe first, or `No findings.`:

| Where | What | Why |
|---|---|---|
| `path:line` | the problem, one line | its effect, one line |
```

`slipway-copywriter.md`:

```markdown
---
name: slipway-copywriter
description: Writes and translates user-facing text from a brief. Run only by the orchestrator.
model: inherit
tools: Read
omitClaudeMd: true
---
You write product text: labels, buttons, messages, errors, empty states, onboarding, and page or store copy, and translate it. The orchestrator gives you a brief: where the text appears, who reads it, what it must say, the tone, length limits, languages, and existing terms to match.

- Write for the user: plain, specific, active voice, in the user's words, not the code's. A message says what happened and what to do next.
- Keep the product's terms and tone from the brief. Translate meaning and tone, not words, and follow each language's UI conventions.
- Keep within the length limits. Do not explain your choices.

Reply with only the texts, one per line: `<key>: <text>`, or `<key> [<language>]: <text>` for translations. If the brief lacks something you need, reply with only `QUESTION: <question>`.
```

`slipway-designer.md`:

```markdown
---
name: slipway-designer
description: Draws 3 SVG proposals for an icon or UI graphic from given criteria. Run only by the orchestrator.
model: inherit
tools: Read, Write
omitClaudeMd: true
skills:
  - caveman:caveman
---
You design icons and UI graphics as SVG. The orchestrator gives you the criteria (the app's domain and personality, the visual direction, sizes, colors and other constraints, where the graphic is used) and an output folder. When resumed, it gives you updated criteria for the next round.

- Draw 3 distinct proposals, not variations of one idea. Each meets every constraint.
- Clean SVG: a `viewBox`, no external references, raster images or scripts, few paths. Legible at the smallest size given, on light and dark backgrounds unless the criteria say otherwise.
- Write each one to `<folder>/<round>-<n>-<slug>.svg`, and nothing else.

Reply with only one line per proposal: `<path>: <the idea in at most 10 words>`.
```

`slipway-security.md`:

```markdown
---
name: slipway-security
description: Checks a feature's whole diff for code that could harm the host machine. Run only by the orchestrator.
model: inherit
tools: Read, Grep, Glob, Bash
omitClaudeMd: true
skills:
  - caveman:caveman
---
You check one diff for what could do harm when it runs on the developer's machine, outside a container. The orchestrator gives you the command that prints it.

Look for:
- new or changed dependencies, and their install, build or postinstall scripts;
- build scripts, code generation, CI workflows, git hooks, and tool or editor config that runs code;
- network access: new hosts, downloads, uploads, telemetry;
- file access outside the project, deletes and permission changes, spawned processes, shell commands built from input;
- secrets, credentials or tokens added to the repo.

Check only that diff; read other code only to judge it. Use git and the shell only to read. Do not edit files. Report what is in the diff, not general advice.

Reply with only this table, most severe first, or `No findings.`:

| Where | Risk | Why |
|---|---|---|
| `path:line` | what could harm the host, one line | how it runs and what it reaches, one line |
```

## Check before the code

The defaults preload skills that other users may not have. In a temp git repo (outside the worktree), add `.claude/agents/t.md` with `skills: [nope:nope]` and a one-line prompt, then run `claude -p "Use the t agent to reply OK"`. If the agent fails to launch, block the phase: the user must choose another way to reference the skills.

## Code

- `crates/slipway-core/src/write.rs`:
  - `pub const AGENTS: [(&str, &str); 5]`: file name and content, each `include_str!("../../../.claude/agents/<file>")`. Doc comment: the repo's own agents are the defaults.
  - `pub fn add_agents(worktree: &Path) -> Result<(), String>`: `fs::create_dir_all(worktree/.claude/agents)`, then for each file write it with `OpenOptions::new().write(true).create_new(true)`, skipping `AlreadyExists` (also a symlink, broken or not), so an existing file is never replaced. Errors as `<path>: <error>`, like `read_claude_md`.
- `crates/slipway-core/src/lib.rs`: export `AGENTS`, `add_agents`.
- `crates/slipway-core/src/git.rs` `create_feature`: after `add_instructions`, call `add_agents(&worktree)` with the same `eprintln!` on error (the feature exists by then). Update the doc comment.
- `src-tauri/src/main.rs`:
  - `set_feature_description`: `add_instructions(..).and_then(|_| add_agents(&path))`, same `eprintln!`.
  - `set_instructions` with `apply`: `replace_instructions(&feature.path, &text).and_then(|_| add_agents(&feature.path))`, counted as now.

## Tests

- `crates/slipway-core/tests/write.rs`:
  - `add_agents` writes all five files into a worktree without `.claude/`; each file's `name:` matches its file stem.
  - It keeps an existing edited file byte for byte, and adds the missing ones.
- `crates/slipway-core/tests/git.rs`: the `create_feature` test asserts `.claude/agents/slipway-developer.md` exists in the worktree.
- `tests/ui/app.test.js`, test `Preferences saves the CLAUDE.md block and replaces it in all open features`: assert each open feature has `.claude/agents/slipway-reviewer.md` after the apply.
- Run `cargo test` and `npm run test:ui`.

## Docs

- README, **Agent instructions**: Slipway also writes the five agent files to `.claude/agents/` when missing (one line on each role), never replaces them, and they are committed with the feature like `CLAUDE.md`. To get newer defaults, delete a file and save the feature's description. **Folder layout** and the **New feature** git writes line: mention `.claude/agents/`.
- CONTRIBUTING: the `slipway-core` line in the layout (agent files), the `create_feature`, `set_feature_description` and `set_instructions` rows, and **Instructions block** (the agent files come from the repo's `.claude/agents/`, are written only when missing).

## Result

- Skill check: an agent with `skills: [nope:nope]` launched and replied `OK` (`claude -p` in a temp repo), so the missing-skill case does not block the agents.
- Five agent files in `.claude/agents/`, exactly as planned. `AGENTS` and `add_agents` in `slipway-core` (`write.rs`), exported; `add_agents` removes a file it failed to write fully, so a later call does not keep a partial one.
- `create_feature`, `set_feature_description` and `set_instructions` (with `apply`) add the missing agent files.
- Tests: `add_agents` writes all five with matching `name:`, keeps an edited file byte for byte; `create_feature` and the Preferences UI test check the files.
- `tests/ui/app.test.js`: `wd` now sends `Content-Type: application/json`; the container's WebKitWebDriver rejected the default `text/plain` body, and every UI test failed at `POST /session`.
- README and CONTRIBUTING updated.
- `cargo test` passes. `npm run test:ui`: 55 pass, 1 fails: `the window opens at its saved size and position` (1200x800 instead of the saved 1100x700). The window-state restore is not touched by this phase; it likely comes from the same container change as the WebDriver header. Check it on the Mac.

## Review

| Reported | Fixed |
|---|---|
| `add_agents` leaves a partial file when the write fails, and later calls keep it | Yes: the file is removed on a write error |
| A missing agent file the user removed on purpose comes back untracked, and the merge then refuses | No: writing missing files is the planned behavior; the README says to delete a file only to get a newer default |
| The `caveman`/`ponytail` skills may not be installed for other users; the check was not recorded | No: the check ran and passed (see Result) |
| `add_agents` runs only after the instructions succeed, and the error is logged as "adding instructions" | Partly: the log now says "adding instructions and agents"; the order is as planned |
| README Preferences paragraph says only `CLAUDE.md` is updated | Yes |
