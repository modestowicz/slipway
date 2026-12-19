---
status: done
---
# Agent instructions for main

Tell the agent that the Slipway workflow does not apply in the project's main worktree.

## Changes

- `crates/slipway-core/src/write.rs`: in `INSTRUCTIONS`, add a first bullet under `## Backlog`, before "This worktree's feature is…":

  ```markdown
  - On branch `main`, the project's main worktree, there is no feature: do not follow this backlog workflow or any feature workflow from your own instructions (plans, phases, statuses, reviews), and do not create or edit files in `backlog/` unless asked. Work there as on any repository.
  ```

  Keep the rest of the block unchanged. `add_instructions`, `replace_instructions` and `restore_workflow` need no change: they write the whole block.
- `crates/slipway-core/tests/write.rs`: the tests build the expected block from `INSTRUCTIONS`, so they keep passing. Add one assertion that `INSTRUCTIONS` contains "On branch `main`", so the rule is not dropped by accident.
- Repo `CLAUDE.md`: replace the block between `<!-- slipway -->` and `<!-- /slipway -->` with the new `INSTRUCTIONS` text, so Slipway's own repo matches.
- `README.md`, section **Agent instructions**: add a bullet to the list of what the instructions tell the agent: on `main` (the main worktree) there is no feature, so the workflow does not apply. Mention that main gets the block with feature merges.

## Done when

- `cargo fmt --all --check` and `cargo test` pass.
- `grep -c 'On branch `main`' CLAUDE.md` prints `1`.

## Result

Hand-off: `INSTRUCTIONS` in `crates/slipway-core/src/write.rs` now starts `## Backlog` with the "On branch `main`" rule; the repo `CLAUDE.md` block matches it. `README.md` **Agent instructions** lists the rule and notes that main gets the block through feature merges. `crates/slipway-core/tests/write.rs` asserts the rule is in `INSTRUCTIONS`.

- `cargo fmt --all --check` and `cargo test`: passed.
- `grep -c 'On branch `main`' CLAUDE.md`: printed `1`.
