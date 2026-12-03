# Remove feature option

Add an option in desktop and phone app to remove the feature without merging it. It should do what merge does, apart from merging, so: remove worktree, remove branch.

## Decisions

- **Merge also deletes the branch.** After removing the worktree, merge runs `git branch -D <feature>` (`-D`: git never sees a squash-merged branch as merged). README's "The feature branch is kept" goes.
- **Remove** discards an open feature: stop its terminal, `git worktree remove --force <repos>/<Project>-<feature>` (uncommitted and untracked changes are lost), then `git branch -D <feature>` (commits not in `main` are lost). Nothing is merged, and the feature does not go to the Archive: its `backlog/<feature>/` lived only on its branch.
- Remove is always enabled for an open feature, also one with errors or no phases. A merged feature (in the Archive) has no Remove.
- Confirmation: the same plain dialog as Merge, with a danger-styled **Remove** button and a warning that the worktree, the branch and all their unmerged work are deleted. No typing of the name.
- The phone gets Remove too: `remove_feature` is allowed from a paired phone, like `merge_feature`.
- Shared cleanup in `slipway-core`: `remove_feature(repos, project, name, force)` removes the worktree (with `--force` only when `force`), then deletes the branch. Merge calls it with `false`, Remove with `true`.
- A cleanup that fails halfway (worktree gone, branch not deleted) reports `removed, but the branch was not deleted: ...` (merge: `merged, but ...`, also for a failed worktree remove), so the UIs treat the feature as gone and show the error.

WARNING: Remove runs `git worktree remove --force` and `git branch -D` in the repos folder (outside this project), deleting a feature's uncommitted and unmerged work; Merge now also runs `git branch -D`. Both can be triggered from a paired phone. The UI and core tests run them only on temp repos.
