---
status: done
---
# Orchestrator instructions

Rewrite the `CLAUDE.md` block for the orchestrator workflow: subagents, the security check as the last planned phase, and no 5-hour usage check.

## Code

- `crates/slipway-core/src/write.rs`: replace `DEFAULT_INSTRUCTIONS` with the text below.
- `CLAUDE.md` at the repo root: replace its `## Backlog` section (to the end of the file) with the same text, so this repo works the same way.

The four bullets under `## Backlog` stay as they are now (shown here as `<unchanged>`); everything after them is new:

````markdown
## Backlog

<unchanged: the four bullets on the feature folder, phase file name, phase file content and keeping files valid>

### Agents

This session is the orchestrator: only it plans, edits the backlog, commits, talks to the user and runs subagents. Subagents cannot run subagents and never ask the user. The agents are in `.claude/agents/`:

- `slipway-developer` implements one phase. Input: the phase file path, plus answers or context. Output: status, changed files, tests, notes.
- `slipway-reviewer` reviews one diff. Input: the command that prints it and the phase file path. Output: a `Where | What | Why` table.
- `slipway-copywriter` writes and translates user-facing text. Input: a brief. Output: the texts.
- `slipway-designer` draws 3 SVG proposals. Input: the criteria and an output folder. Output: the file paths.
- `slipway-security` checks the feature's diff for harm to the host machine. Input: the diff command. Output: a `Where | Risk | Why` table.

A subagent reading this: skip this `## Backlog` section and follow your own instructions.

Keep context small, yours and the subagents':

- Give a subagent only its input: paths, not file contents or conversation history.
- Resume a subagent (`SendMessage` with its ID) when its context helps the next step: the developer for answers and fixes in its phase, the reviewer to re-review fixes, the designer for the next round. Start a new developer and reviewer for each phase.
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
5. Verify each reported item against the code. Fix the ones you agree with: small fixes yourself, larger ones by resuming the developer. When the fixes are not trivial, run `git add -N .` and resume the reviewer with `git diff -- . ':!backlog'` (only the changes since the review).
6. Document the result in the phase file under `## Result`, from the developer's report and your fixes. Add a `## Review` table, one row per item:

   | Reported | Fixed |
   |---|---|
   | What was reported | Yes, or No: why |

7. Set its status to `done` and commit the phase's changes with it.

In the security phase, steps 2 to 5 are: run `slipway-security` with `git diff main...HEAD`, verify each finding, and add each confirmed one to `meta.md` as a line starting with `WARNING:`. Document the findings and your verdicts under `## Result`. When all phases are `done` and the plan has no security phase, run this check before you finish.

To block a phase (a problem you cannot fix, or a decision only the user can make): set its status to `blocked`, document the reason in the phase file under `## Blocked`, and stop implementation.
````

## Docs

- README, **Agent instructions**: replace the bullets on implementing and blocking: the agent works as an orchestrator that runs the five subagents (developer, reviewer, copywriter, designer, security), keeps their input small and resumes them when useful; each phase gets a documented result, a review and its own commit; the plan ends with a security phase that adds `WARNING:` lines to `meta.md`; the agent blocks a phase on a problem it cannot fix or a decision only you can make. Drop the 5-hour usage window.
- README: note that saved custom instructions (Preferences) keep the old text; replace them with the new default to get this workflow.

## Tests

- No test checks the old text; after the change `grep -rn '5-hour' crates src-tauri web tests CLAUDE.md README.md` finds nothing. `check_instructions(DEFAULT_INSTRUCTIONS)` must still pass: the text has no markers.
- Run `cargo test` and `npm run test:ui`.

## Result

- `DEFAULT_INSTRUCTIONS` in `crates/slipway-core/src/write.rs` and the `## Backlog` section of the repo's `CLAUDE.md` now hold the orchestrator text from this phase, with the four format bullets unchanged.
- `instructions_are_added_once` in `crates/slipway-core/tests/write.rs` checked the old last line; it now checks the new one.
- README **Agent instructions**: bullets on the orchestrator, phase review, security phase and blocking; the 5-hour window is gone. A note says saved custom instructions keep the old text.
- `grep -rn '5-hour' crates src-tauri web tests CLAUDE.md README.md` finds nothing.
- `cargo test` passes. `npm run test:ui`: 56 pass. A first run had 2 flaky failures (the saved window size, and the project form title), both passing on the rerun.

## Review

| Reported | Fixed |
|---|---|
| The repo's `CLAUDE.md` lost its `<!-- /slipway -->` end marker, so a replace would run to the end of the file | Yes: the marker is back |
| Step 7 does not say to stage the review fixes and intent-to-add files before the commit | Yes: step 7 now stages all changes (`git add -A`) before the commit |
