---
status: done
---
# Merge button

`merge_feature` command and the button in the feature view.

- `src-tauri/src/main.rs`: `merge_feature(project, feature)` command (async): `slipway_core::merge_feature`, then kill and drop the feature's terminal from the terminals state, then `slipway_core::remove_feature`. Register it.
- `web/api.js`: export `mergeFeature(project, feature)`.
- `web/app.js`: `Merge` button (`id="merge-feature"`) in `.feature-head` next to **Edit description**, `disabled` unless the feature has phases, all `done`, and no errors; a `title` says why when disabled. Click opens the `create` dialog: "Merge <feature> into main and remove <path>?", Cancel and Merge, and a `form-error` for git's stderr. On success close the dialog, forget the terminal view for the feature, `go` to `#/projects/<project>/archive` and `load()`.
- `web/style.css`: only if the disabled button needs a style.
- UI tests in `tests/ui/app.test.js`: the button is disabled with a `todo` phase; with all phases `done` and committed, Merge then confirm lands on the archive with the feature listed and the worktree folder gone; a dirty feature worktree shows the error in the dialog and keeps the feature on the board.
- README: feature view sentence, `merge_feature` in the commands table, the merge in the git writes list, and replace "The app never deletes projects or features" (it now removes a merged feature's worktree, never a project or a branch).

## Result

- `merge_feature` command in `src-tauri/src/main.rs`: `slipway_core::merge_feature`, then removes the feature's terminal from the state, kills it and waits up to 5 s for its exit (an `exited` channel from the waiter thread), then `slipway_core::remove_feature`. Registered.
- `api.mergeFeature(project, feature)`.
- `web/app.js`: **Merge** (`#merge-feature`) next to **Edit description** in a `.feature-actions` row, shown in the backlog view only (like **Edit description**). `mergeBlocker` gives the disabled `title`: `The feature has no phases yet`, `Fix the errors first`, `All phases must be Done`. The dialog shows "Merge <feature> into main and remove <path>?" and git's error in `.form-error`. On success, or on `merged, but ...`, it forgets the feature's xterm and terminal view (not disposed: the last output may still arrive). On success it goes to the Archive (`go` loads), or only loads if the dialog was closed meanwhile; an error with the dialog closed shows in the header error.
- `web/style.css`: a disabled button style (`opacity: 0.5`, no hover change); `#edit-description` margin moved to `.feature-actions`.
- UI tests on `Created/first`: disabled with a `todo` phase, error in the dialog for an uncommitted phase file, merge after commit lands on the Archive with the worktree gone. `npm run test:ui`: 24 pass.
- The `remove_feature` error now says to remove the worktree with `git worktree remove`.
- README: feature view, git writes (merge), the never-deletes line, the `merge_feature` command.

## Review

| Reported | Fixed |
|---|---|
| `remove_feature` runs right after the kill, before the process has exited | Yes: waits up to 5 s for the exit |
| After `merged, but the worktree was not removed`, the UI offers no retry | Yes, partly: the error says to run `git worktree remove`, and the README says so. No in-app retry: out of the plan's scope |
| On `merged, but ...` the frontend keeps the killed terminal's state | Yes |
| The xterm is disposed while the killed process may still send output | Yes: not disposed, only forgotten |
| An error after Escape lands in a closed dialog; success navigates even if the dialog was dismissed | Yes: checks `dialog.open`, as `openCreate` does for a dismissed form |
| The disabled reason is only in `title`, which disabled buttons may not show | No: the plan asks for `disabled` with a `title`. Check the tooltip on macOS and Windows |
| The terminal keeps running during the checks and the merge, so the branch can change in between | No: a narrow race; git merges whatever the branch holds at that moment |
| Other operations in progress on main (cherry-pick, revert) are not caught like `MERGE_HEAD` | No: their conflicts show in the tracked-files check, and git's error explains the rest |
