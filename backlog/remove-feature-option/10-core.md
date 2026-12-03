---
status: done
---
# Core: remove worktree and branch

`slipway-core` cleanup shared by Merge and Remove.

- `crates/slipway-core/src/git.rs`: `remove_feature(repos, project, name, force: bool)`:
  1. `project_root` checks as now.
  2. `git -C <root> worktree remove [--force] <repos>/<project>-<name>`. Error: `the worktree was not removed: <git error>\nRemove it with git worktree remove.`
  3. `git -C <root> branch -D <name>`. Error: `the branch was not deleted: <git error>\nDelete it with git branch -D <name>.`
  The caller adds its prefix (`merged, but ` or `removed, but `).
  Update the doc comment: called after `merge_feature` (`force = false`) and by Remove (`force = true`). Note why `-D`: a squash-merged branch is never an ancestor of `main`.
- Tests in `crates/slipway-core/tests/git.rs`:
  - `merges_and_removes_a_feature`: pass `false`; assert the branch is gone (`git rev-parse --verify -q refs/heads/f` fails).
  - New `removes_an_unmerged_feature_with_changes`: a feature with a commit, an uncommitted tracked change and an untracked file; `remove_feature(.., true)` removes the worktree and branch, `main` is unchanged, `scan_project` lists no feature and no archive entry.
  - New: `remove_feature(.., false)` on a dirty worktree fails and keeps worktree and branch.
  - New: `branch -D` fails (a `.git/refs/heads/f.lock` file in the main repo): worktree gone, error starts `the branch was not deleted`.
- Run `cargo test`.

## Result

- `remove_feature(repos, project, name, force)` in `crates/slipway-core/src/git.rs`: `worktree remove [--force]`, then `branch -D`, with the planned errors and no prefix.
- `src-tauri/src/main.rs` `merge_feature` passes `false` and adds `merged, but ` already in this phase, so the app keeps compiling and Merge keeps its error prefix.
- Tests: `merges_and_removes_a_feature` asserts the branch is gone; new `removes_an_unmerged_feature_with_changes`, `keeps_a_dirty_feature_without_force`, `reports_a_branch_that_was_not_deleted`. `cargo test` passes, `cargo check -p slipway-app` builds.

## Review

| Reported | Fixed |
|---|---|
| A missing worktree folder fails `worktree remove`, so `branch -D` never runs | No: a feature is only listed when its worktree folder exists, so the app never offers Merge or Remove for it |
| A locked worktree needs a second `--force` | No: a lock is a deliberate protection; the error says to remove it with `git worktree remove` |
