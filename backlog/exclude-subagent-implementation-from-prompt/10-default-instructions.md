---
status: done
---
# Default instructions

Replace the default `CLAUDE.md` block with the text in `meta.md`.

- `crates/slipway-core/src/write.rs`, `DEFAULT_INSTRUCTIONS`:
  - In the `### Implementing` paragraph, delete the two sentences starting "Before each phase, compare its scope" and "A subagent that cannot start a reviewer".
  - Step 5: "fix the ones you confirm" becomes "fix the ones you agree with".
- `CLAUDE.md` in the repo root, between `<!-- slipway -->` and `<!-- /slipway -->`: the same two edits, so the block equals `DEFAULT_INSTRUCTIONS`.
- Check: `diff` the block in `CLAUDE.md` against the constant, and the constant against the text in `meta.md`.
- `README.md`: its summary of the default block does not mention subagents; no change.
- Tests: no test checks the removed text. Run `cargo test` and `npm run test:ui` (the instructions dialog test checks the text starts with `## Backlog`).

## Result

- `DEFAULT_INSTRUCTIONS` in `crates/slipway-core/src/write.rs` and the block in the root `CLAUDE.md` no longer have the two subagent sentences, and step 5 says "fix the ones you agree with".
- The `CLAUDE.md` block, the constant and the text in `meta.md` are identical (checked with `diff`).
- `cargo test`: all pass. `npm run test:ui`: 31 pass, 0 fail.

## Review

| Reported | Fixed |
|---|---|
| "also one you are asked to implement directly" has nothing left to contrast with | No: it contrasts asking for one phase with "start implementation" of all phases, not with the subagent path |
| Phase still `inprogress`, no review table or commit yet | No: expected at the review step |
