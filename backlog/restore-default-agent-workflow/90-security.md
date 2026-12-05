---
status: done
---
# Security

Run `slipway-security` on `git diff main...HEAD`.

## First run

`slipway-security` on `git diff main...HEAD` reported 3 findings:

- `crates/slipway-core/src/write.rs:201`, `replace_agents` follows a symlinked agent file to any path and overwrites it: confirmed. The code canonicalizes and writes the target with no worktree check, and `restore_workflow_commits_a_symlink_target_inside_the_worktree` writes a file outside the worktree. Added as a `WARNING:` in `meta.md`.
- `crates/slipway-core/src/write.rs:159`, `replace_instructions` writes through a `CLAUDE.md` symlink, now reachable from the restore button: confirmed, same class. Added as a `WARNING:` in `meta.md`.
- `crates/slipway-core/src/git.rs:149-153`, restore runs `git commit`, and so the repo's hooks, in every open feature without asking: rejected. The commit is a plan decision, the hooks are the repo's own and already run on every commit the user or the agents make in these worktrees, and the button press is the user's request.

Rerun after phase 30, which addresses both warnings: remove the `WARNING:` lines in `meta.md` that no longer hold, and document the new run under `## Result`.

## Result

Second run, after phase 30. Both `WARNING:` lines from the first run were removed from `meta.md`: `add_instructions`, `replace_instructions`, `add_agents` and `replace_agents` now write only through `real_path`, which refuses links outside the worktree and broken links, and checks `.claude` before creating folders. `slipway-security` reported 2 findings:

- `crates/slipway-core/src/git.rs:97`, restore runs `git add` and `git commit`, and so the repo's hooks, in every open feature: rejected, for the same reasons as in the first run. The commit is limited with `--` to `CLAUDE.md`, the `slipway-*` agent files and link targets inside the worktree.
- `crates/slipway-core/src/write.rs` `real_path`, a link swapped between the check and the write could still send the write outside the worktree: rejected. It needs a local process that already writes to the user's worktree as the user, so it gains nothing, and the window is short. The diff narrows the risk overall: before, writes followed links with no check.

No new `WARNING:` lines.
