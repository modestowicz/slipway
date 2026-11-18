# Add merge button

Add merge button to the feature view in the UI. The button should be active when all tasks are Done. It should merge the feature worktree to the main branch in the main worktree and remove the feature worktree.

## Plan

A **Merge** button in the feature view merges the feature branch into `main` in the main worktree, then removes the feature worktree. The feature then counts as merged (its `backlog/<feature>/` is in main) and shows in the Archive tab.

- Enabled only when the feature has at least one phase, every phase is `done`, and no phase or `meta.md` has an error. The backend checks the same rule, so a stale UI cannot merge too early.
- Steps, in `slipway-core` (git without a shell, as for create):
  1. Refuse unless the main worktree is on `main` and has no uncommitted changes to tracked files, and the feature worktree has no uncommitted or untracked changes (those would never reach main).
  2. `git -C <Project> merge --no-edit <feature>`. Your git config decides fast-forward or merge commit. On failure, `git merge --abort` puts main back, and the error is git's stderr.
  3. Kill the feature's terminal process, if one runs (it holds the worktree as its working folder).
  4. `git -C <Project> worktree remove <Project>-<feature>`, without `--force`. If it fails, the merge stays and the error says the worktree was not removed.
- The branch is kept; `git branch -d` removes it by hand. A merged feature name is already refused by **New feature**.
- Confirmation in the app's own `<dialog>` (as **Edit description**), not a native dialog: no new permission, and the UI tests can click it.

Out of scope: choosing the target branch, squash or rebase, resolving conflicts in the app, pushing, deleting the branch.

Checked by hand: removing the worktree right after killing its terminal on Windows, where an open handle can block the delete.

WARNING: The app now writes to the user's main worktrees: `git merge` into `main` of a project, and `git merge --abort` after a failed merge (refused when a merge is already in progress). Run on the host, the UI tests and `cargo test` do this only in temp repos.
WARNING: The app now deletes a folder outside its own project: `git worktree remove <repos>/<Project>-<feature>` (without `--force`, so git refuses a worktree with changes), and it kills the feature's terminal process before that.
