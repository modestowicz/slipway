---
status: done
---
# Merge in slipway-core

`merge_feature` and `remove_feature` in `crates/slipway-core/src/git.rs`.

- Let the `git` helper return stdout (trimmed `String`), so the checks can read `git symbolic-ref --short HEAD` and `git status --porcelain`. Existing callers ignore it.
- `merge_feature(repos, project, name)`: validate names as `create_feature` does; find the feature with `scan` and refuse unless it is open, has phases, all `done`, and no `error` on it or its phases. Refuse unless main is on `main` with `status --porcelain --untracked-files=no` empty, and the feature worktree's `status --porcelain` is empty. Then `merge --no-edit <name>`; on failure run `merge --abort` (ignore its error) and return the merge's stderr.
- `remove_feature(repos, project, name)`: `git -C <Project> worktree remove <worktree>`. On failure: `merged, but the worktree was not removed: <stderr>`.
- Tests (temp repos with real git, like the create tests): merge then remove moves the feature to the archive and deletes the folder; refused with a `todo` phase, with no phases, with an invalid phase, with a dirty main, with main on another branch, with an untracked file in the feature; a conflict returns an error and leaves main clean on its old commit.

## Result

- `git` returns trimmed stdout. Its error is stderr and stdout joined: a merge conflict (`CONFLICT ...`) is reported on stdout.
- `project_root` holds the name and project checks, shared by `create_feature`, `merge_feature` and `remove_feature`.
- `merge_feature` refuses with: the feature's `meta.md` error, `the feature has no phases`, `phase not done: <file>` (also for a phase with an error), `<main> is not on main` (also a detached HEAD), `<main> has a merge in progress` (`MERGE_HEAD` exists), `<worktree> is not on <name>`, `<path> has uncommitted changes` (main: tracked files only; feature: also untracked, `--untracked-files=all`), `feature already merged: <name>`, `feature not found: <name>`. Then `merge -q --no-edit`; on failure `merge --abort` and git's message.
- `remove_feature`: `worktree remove`, error prefixed `merged, but the worktree was not removed:`.
- Tests in `crates/slipway-core/tests/git.rs`: merge and remove, the refusals, a conflict. `cargo test` passes.

## Review

| Reported | Fixed |
|---|---|
| `merge -q` might hide the CONFLICT message | No: checked, git prints it on stdout with `-q`; the conflict test covers it |
| An untracked file in main that the merge would overwrite fails the merge | No: git refuses before changing anything, and its message reaches the user, as planned |
| `remove_feature` recomputes the worktree path instead of using the scanned one | No: same path by construction |
| `scan_project` re-checks the project after `project_root` | No: harmless, covers a folder removed in between |
| No test for the `remove_feature` error prefix | No: needs a worktree git refuses to remove; covered in the UI phase by the flow |
| Detached HEAD shows git's `not a symbolic ref` error instead of `is not on main` | Yes |
| `ok_or(format!(..))` allocates eagerly | Yes: `ok_or_else` |
| Feature worktree on another branch passes the checks but the stale `<name>` branch is merged | Yes: refuse unless the worktree is on `<name>` |
| `status --porcelain` follows `status.showUntrackedFiles`, so untracked feature files can slip through | Yes: `--untracked-files=all` |
| `merge --abort` can throw away a merge the user has in progress in main | Yes: refuse when `MERGE_HEAD` exists |
| The error drops stdout's `CONFLICT` lines when stderr also has output | Yes: both are joined |
| An already-merged feature returns `feature not found` | Yes: `feature already merged: <name>` |
| `remove_feature` does not check that the feature was merged | No: it is only called after `merge_feature`, as planned |
| No test for the `meta.md` error refusal | Yes |
| `CONFLICT` assert fails under a non-English git locale | Yes: `LC_ALL=C` in the test environment |
