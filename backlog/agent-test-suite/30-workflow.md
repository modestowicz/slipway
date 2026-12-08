---
status: done
---
# Single-agent workflow

The shipped workflow change that came out of the results. It stays after the suite's removal.

## Implementation

- `INSTRUCTIONS` (`crates/slipway-core/src/write.rs`) and this repo's `CLAUDE.md` block, kept equal: `### Agents` replaced by `### Planning` and `### Implementing`. One agent plans and implements every phase. Each phase: implement and test, stage, have another agent review `git diff --cached -- . ':!backlog'` (the default review skill if there is one; started once, resumed with `SendMessage` for later phases), fix agreed findings and re-test, write `## Result` and a `## Review` table (one `No findings.` row when empty), commit. Crash, data-loss and bad-input findings are never out of scope. The last phase is a security check by the main agent; risks become `WARNING:` lines in `meta.md`. A review agent skips the `## Backlog` section.
- No agent files: `AGENTS`, `add_agents`, `replace_agents` and this repo's five `.claude/agents/slipway-*.md` removed. `create_feature`, `set_feature_description` and `restore_workflow` handle only the `CLAUDE.md` block; old `slipway-*` files in features are left alone. `real_path` handles only `CLAUDE.md`: a link resolves to its target, refused when broken or outside the worktree.
- `web/app.js` Restore hint and `web/api.js` comment name only the `CLAUDE.md` block. `README.md` and `CONTRIBUTING.md` updated.
- Tests: agent file tests removed from `crates/slipway-core/tests/write.rs`; `tests/git.rs` and the UI Restore test use an edited `CLAUDE.md` and check an old agent file is neither changed nor committed. `cargo test` and `npm run test:ui` (56/56) passed.
- Security check of `git diff main...HEAD`: no new dependencies, scripts or network access in the shipped code; the simpler `real_path` and `restore_workflow` write and commit nothing outside the worktree. Every confirmed risk was in the test suite runner (`bypassPermissions`, host guard, full environment), gone with the suite.
