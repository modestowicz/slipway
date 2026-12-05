---
status: done
---
# Orchestrator instructions: review loop

Change the implementing steps so the review goes to the developer and its verdict table goes into the phase file.

## Code

Apply the same text change to both copies, which must stay identical:

- `crates/slipway-core/src/write.rs`: `DEFAULT_INSTRUCTIONS`.
- `CLAUDE.md` at the repo root: the `## Backlog` section.

Changes:

- `### Agents`, the "Resume a subagent" bullet: drop "the reviewer to re-review fixes".
- `### Agents` list, the `slipway-developer` line: `implements one phase and answers its review. Input: the phase file path, plus answers, context or the reviewer's table. Output: status, changed files, tests, notes, and a `Where | What | Verdict | Why` table for a review.`
- Step 5 becomes: Unless the reviewer reports `No findings.`, resume the developer with the reviewer's table. It alone confirms or rejects each finding, fixes the confirmed ones, and replies with a `Where | What | Verdict | Why` table (`fixed` or `rejected`, with what was changed or the grounds). Do not check its verdicts and do not run another review.
- Step 6: the `## Review` table is the developer's table, copied unchanged. Replace the `Reported | Fixed` example with:

  ```
     | Where | What | Verdict | Why |
     |---|---|---|---|
     | `path:line` | What was reported | fixed or rejected | What was changed, or the grounds |
  ```

`README.md`, `### Agent instructions`: the bullet "how to implement the plan phase by phase…" says each phase gets a review by the reviewer agent, answered by the developer agent, which fixes or rejects each finding. In the agent list, `slipway-developer` "implements one phase and fixes or rejects its review findings".

## Tests

- `cargo test`.
- `diff <(sed -n '/^## Backlog/,/^<!-- \/slipway -->/p' CLAUDE.md | sed '$d') <(sed -n '/DEFAULT_INSTRUCTIONS: &str = "## Backlog/,/^";$/p' crates/slipway-core/src/write.rs | sed '$d;1s/.*"//')` prints nothing (both copies identical).

## Result

- `CLAUDE.md` `## Backlog` and `DEFAULT_INSTRUCTIONS` in `crates/slipway-core/src/write.rs`, same text: the developer agent line now covers answering the review; the "Resume a subagent" bullet no longer re-runs the reviewer; step 5 resumes the developer with the reviewer's table (skipped on `No findings.`), with no verdict check and no re-review; step 6 copies the developer's `Where | What | Verdict | Why` table unchanged and drops "and your fixes" from its lead-in.
- The security-phase paragraph is unchanged, as `meta.md` decides.
- `README.md` `### Agent instructions`: the implementing bullet and the `slipway-developer` entry describe the developer answering the review.
- `cargo test`: pass. The phase's `diff` of both copies prints nothing.

## Review

| Where | What | Verdict | Why |
|---|---|---|---|
| - | No findings. | - | - |
