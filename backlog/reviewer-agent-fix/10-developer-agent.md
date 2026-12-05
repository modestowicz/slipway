---
status: done
---
# Developer agent: review answers

Teach `slipway-developer` to answer a review: verify each finding, fix the confirmed ones, reject the others with grounds, and reply with a verdict table.

## Code

`.claude/agents/slipway-developer.md` (embedded by `AGENTS` in `crates/slipway-core/src/write.rs`, no code change there):

- First paragraph: the orchestrator gives the phase file path and, at times, answers, extra context, or a reviewer's `Where | What | Why` table for the developer's changes.
- Add a bullet: when given a review table, check each finding against the code. Fix the ones that are right, reject the others with concrete grounds (the code or the phase file shows it is wrong or out of scope). Run the phase's tests again. Do not fix things the table does not list.
- Reply format: keep the four lines as they are. Add, only when answering a review, this table after `NOTES`, one row per finding in the reviewer's order:

  ```
  | Where | What | Verdict | Why |
  |---|---|---|---|
  | `path:line` | the finding, one line | fixed | what was changed, one line |
  | `path:line` | the finding, one line | rejected | the grounds, one line |
  ```

Keep the file short and in the style of the other agent files.

## Tests

- `cargo test` (the agent file is embedded with `include_str!`).

## Result

- `.claude/agents/slipway-developer.md`: the first paragraph names the reviewer's `Where | What | Why` table as possible input. A new bullet says how to answer it: check each finding, fix the right ones, reject the others with grounds, rerun the phase's tests, fix nothing outside the table. After the four reply lines, a `Where | What | Verdict | Why` table is added only when answering a review.
- The `slipway-developer` line in `DEFAULT_INSTRUCTIONS` (`crates/slipway-core/src/write.rs`) is unchanged here: phase 20 changes it.
- `cargo test`: pass.

## Review

| Reported | Fixed |
|---|---|
| No findings. | - |
