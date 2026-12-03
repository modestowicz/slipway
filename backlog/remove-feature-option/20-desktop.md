---
status: done
---
# Desktop: Remove command and button

`remove_feature` command, Merge deleting the branch, the Remove button, tests and docs.

- `src-tauri/src/main.rs`:
  - `merge_feature`: call `slipway_core::remove_feature(&repos, &project, &feature, false)`, error mapped to `merged, but <error>` (the prefix the web and phone UIs check).
  - New command `remove_feature(app, project, feature)` (async): `find_feature` (open features only, so a merged one is refused with `feature not found`), `terminal::stop`, then `slipway_core::remove_feature(.., true)`. A worktree error is returned as is (nothing changed); a branch error becomes `removed, but <error>`. Register it.
- `web/api.js`: `removeFeature(project, feature)`.
- `web/app.js`:
  - `ICONS.remove` (a trash icon, same 16×16 stroke style as the others).
  - **Remove** button (`id="remove-feature"`) in `.feature-actions` after **Merge**, always enabled.
  - `openRemove()`, modelled on `openMerge()`: title `Remove <title>`, text `Delete the worktree and the branch <name> of <title>? Uncommitted changes and commits not merged into main are lost.`, the path, `form-error`, Cancel and a `primary danger` **Remove** submit. On success, or on an error starting `removed, but`: forget the terminal (as in merge). On success close the dialog and `go(projectHash)` (the Backlog tab, which selects the next open feature) or `load()` if the dialog was closed meanwhile; errors as in merge.
  - Merge dialog text: `Squash merge <title> into main as one commit and remove its worktree and branch?`
- `web/style.css`: `.primary.danger` like the phone's (`#d23f31`, not `--danger`, for contrast in dark mode), if not there yet.
- `tests/ui/app.test.js`:
  - Update `confirmMerge`'s expected text; in the merge test assert the branch `first` is gone.
  - New test: a feature with an uncommitted file; Remove, confirm; the worktree folder and branch are gone, `main` unchanged, the feature is not in the sidebar or Archive, the hash is on the project's backlog, the saved view no longer names it.
- Docs:
  - README: Merge steps (delete the branch), drop "The feature branch is kept…", new "Removing a feature" section, Remove in the git writes list, replace "Slipway never deletes projects or branches…" (it deletes a merged or removed feature's worktree and branch, never a project), feature view description, Security note (a paired phone can also remove features).
  - CONTRIBUTING: `remove_feature` row in the commands table, `merge_feature` row (deletes the branch), merge git commands line.
- Run `cargo test` and `npm run test:ui`.

## Result

- `src-tauri/src/main.rs`: new `remove_feature` command (`find_feature`, `terminal::stop`, `slipway_core::remove_feature(.., true)`; an error starting `the branch was not deleted` gets the `removed, but ` prefix, a worktree error is returned as is). `merge_feature` was already updated in the core phase.
- `web/app.js`: `openMerge()` became `openEndFeature({verb, text, danger, call, partial, done})`, shared by `openMerge()` (goes to the archive) and `openRemove()` (`primary danger` button, goes to `projectHash`). Trash icon `ICONS.remove`, **Remove** button `#remove-feature` after Merge, always enabled. Merge text mentions the branch.
- `web/api.js`: `removeFeature`. `web/style.css`: `button.primary.danger` (`#d23f31`, also on hover).
- `tests/ui/app.test.js`: new merge text, merge test asserts the branch is gone; new Remove test (committed and uncommitted work, worktree and branch gone, `main` unchanged, not in the sidebar or Archive, lands on the next open feature, saved view no longer names it).
- README: Merge steps, Removing a feature section, git writes list, feature view, Security. CONTRIBUTING: `merge_feature` and `remove_feature` rows, git commands line.
- On a partial failure (`merged, but` / `removed, but`) the dialog closes, the app goes where a success would, and the error shows in the error bar; a UI test covers it for Remove (a locked branch ref).
- `cargo test` and `npm run test:ui` (55 tests) pass. The Remove button and icon were not checked visually.

## Review

| Reported | Fixed |
|---|---|
| The dialog stays open after a `removed, but` / `merged, but` error, so a second submit fails with `feature not found` | Yes: the dialog closes, the app goes to the backlog (Remove) or archive (Merge) and shows the error; new UI test |
| "Nothing changed" is wrong for a failed worktree remove: the terminal was stopped, `--force` may have deleted files | Yes: README, CONTRIBUTING and the comment say the feature stays open |
| README Security note claims phone Remove before phase 30 adds it | Yes: moved to phase 30 |
| The Remove test's saved-view check passes when the view is missing | Yes: asserts `my-new-feature` |
