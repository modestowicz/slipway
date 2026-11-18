# Squash merge

Merge initiated by Merge button should squash commits from the worktree branch and commit with feature name as commit message.

## Plan

Decisions:

- **Merge** runs `git -C <Project> merge --squash <feature>`, then `git -C <Project> commit -m <title>`, where `<title>` is the feature's name (the `# Name` heading of its `meta.md`, or the name derived from the folder). One commit on `main` with one parent, no body. The user's git config applies (author, hooks, signing); `--ff` is passed so `merge.ff=false`, which git refuses with `--squash`, does not break it.
- The checks before the merge stay as they are (all phases `done`, both worktrees clean, main on `main`, no merge in progress).
- A failed squash or commit runs `git reset -q --merge`, not `git merge --abort`: `--squash` sets no `MERGE_HEAD`, so `--abort` fails. Tested: after an add/add conflict, `reset --merge` restores the conflicted file and removes files the squash added. Main has no uncommitted changes to tracked files (checked before), so nothing of the user's is lost.
- The worktree is removed and the terminal killed as now. The branch is still kept. After a squash, git sees it as not merged, so removing it by hand needs `git branch -D`. The README says so.
- The confirmation dialog text is unchanged. Archive detection is unchanged: it reads `backlog/<feature>/` in main.

Out of scope: choosing between squash and normal merge, editing the commit message, deleting the branch.

WARNING: On a failed squash or commit, Merge now runs `git reset --merge` in the project's main worktree instead of `git merge --abort`. It is refused when a merge, cherry-pick or revert is in progress there and when tracked files have uncommitted changes, so it only drops what the squash staged.
WARNING: Merge now always makes a commit in the main worktree, so the project's commit hooks (`pre-commit`, `commit-msg`, ...) and commit signing run on the host each time; a fast-forward merge ran none before. `cargo test` runs a failing `pre-commit` hook only in a temp repo.
