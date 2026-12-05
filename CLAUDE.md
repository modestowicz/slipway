# Slipway

See `README.md` for the folder layout, file format and app, and `CONTRIBUTING.md` for the code, tests and backend commands. Keep both up to date when behavior changes.

## Running in this container

The agent runs inside a Docker container (see the container instructions for the display, screenshots and `tauri-driver`).

- `cargo test`: `slipway-core` and `slipway-link` tests. Needs `git`. Build output goes to `$CARGO_TARGET_DIR`.
- `npm run tauri dev`: the Tauri app on display `:99`. The app has no `devUrl`; it loads `web/` directly.
- `npm run test:ui`: builds the debug app with `tauri build --debug --no-bundle` (embeds `web/`), then runs `tests/ui/` over `tauri-driver` on port 4444. Stop any `npm run tauri dev` and `tauri-driver` first, so only one app runs on the display and the port is free.
- `web/vendor/xterm/`, `web/vendor/marked/` and `web/vendor/jsqr/` hold vendored builds (versions in `VERSIONS`); replace them from npm, do not edit them.
- Run `cargo test` after Rust changes. Run `npm run test:ui` after UI or command changes.

<!-- slipway -->
## Backlog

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
<!-- /slipway -->
