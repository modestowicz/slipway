---
status: done
---
# App: remove instructions editing, add restore button

Remove the Instructions tab and its backend, and add the restore button to Preferences. The dialog has no tabs left: no General tab either. Depends on phase 10.

## Files

- `src-tauri/src/main.rs`
- `web/api.js`, `web/app.js`, `web/style.css`
- `tests/ui/app.test.js`
- `README.md`, `CONTRIBUTING.md`

## Steps

1. `src-tauri/src/main.rs`:
   - `Config`: delete the `instructions` field. Do not add `deny_unknown_fields`: an old `instructions` key must still load.
   - Delete `fn instructions`, the `get_instructions` and `set_instructions` commands and their `invoke_handler` entries, and unused imports (`DEFAULT_INSTRUCTIONS`, `check_instructions`, `scan` if unused).
   - `set_feature_description`: `add_instructions(&path).and_then(|_| add_agents(&path))`.
   - `create_feature`: drop the instructions argument.
   - New command `restore_workflow(app, project) -> Result<Value, String>`: for each feature in `self::project(&app, &project)?.features`, run `slipway_core::restore_workflow(&feature.path)`. Return `{"restored": <count>, "errors": ["<feature>: <error>", ...]}`. Register it.
2. `web/api.js`: delete `getInstructions` and `setInstructions`; add `restoreWorkflow(project)` with a comment: resolves to `{restored, errors}`.
3. `web/app.js` `openPreferences`:
   - Delete the `tab` parameter, the tabs (`panels`, `buttons`, `show`, the `prefs-tabs` group), the instructions textarea, the apply checkbox, `savedText`, `readError` and the `getInstructions` call. The repos folder and terminal command fields go straight into the form, with no tab heading or wrapper panel. Save handles only the terminal command. Update the comment above the function.
   - When a project is open, add below the terminal command a button `id: 'restore-workflow'`, `type: 'button'`, with the button label from Copy. On click: hide the error, disable the button, call `api.restoreWorkflow(project)`, then show the success text in a `role: 'status'` paragraph, or the partial-failure text with the errors via `showFormError`; a rejected call shows its message via `showFormError`. Re-enable the button after. It does not close the dialog.
   - `changeRepoDir` removes the command field because the project may not be in the new folder: remove the restore button and its status too.
4. `web/style.css`: delete rules no longer used (`.prefs-tabs`, `.prefs-tab`, `.create label.check` if nothing else uses them). Keep the fields spaced as now.
5. `tests/ui/app.test.js`:
   - Replace the test `Preferences saves the CLAUDE.md block and replaces it in all open features` with one for the restore button. Before clicking: write an edited block into one open feature's `CLAUDE.md` (`<!-- slipway -->\nEdited\n<!-- /slipway -->\n`), edit its `.claude/agents/slipway-reviewer.md`, and edit `CLAUDE.md` in an open feature of another project. Open Preferences on the first project, click `#restore-workflow`, wait for the status text. Assert: each open feature of that project has a `CLAUDE.md` with `<!-- slipway -->\n## Backlog` and the end marker and no `Edited`, and all five agent files equal the repo's `.claude/agents/` files; each restored feature has a new last commit `Restore Slipway agent workflow` and a clean `git status` for those paths; the other project's feature and the main worktree are unchanged; the dialog is still open.
   - `Ctrl+, opens Preferences on General`: drop the `prefs-general` assertion and rename it `Ctrl+, opens Preferences`.
6. Docs:
   - `README.md`: Preferences section (no tabs, not even General; the restore button, what it does, its commit with only the restored files), Agent instructions section (drop the custom-text paragraphs; to get the current default or undo edits, use the restore button; agent files: restore replaces them), config section (drop "your edited instructions").
   - `CONTRIBUTING.md`: Instructions block section (drop the text checks and "Text equal to the default is not stored"; restore rewrites a symlink's target and commits only the restored paths, skipping the commit when nothing changed), config example (drop `instructions`), command table (drop `get_instructions` / `set_instructions`, add `restore_workflow`).

## Copy

Brief for `slipway-copywriter`, English only, in the style of the existing Preferences texts:

- Button label in Preferences: restores the default Slipway `CLAUDE.md` block and agent files in every open feature of the open project. Starts from "Restore agent workflow settings in <project>" (`<project>` is the project name).
- Success text after it: how many features were restored and committed (`<n>`; 0 and 1 included).
- Partial failure text: restored `<n>` features, followed by the list of failed features with their errors, one per line.
- One-line hint under the button: edited `CLAUDE.md` blocks and `slipway-*` agent files are overwritten and committed in each feature.

## Tests

`cargo test`, then `npm run test:ui` (stop any `npm run tauri dev` and `tauri-driver` first).

### Texts

From `slipway-copywriter`; partial texts reworded, since a failed feature may have its files restored but not committed. `<errors>` is one `<feature>: <error>` per line.

- Button: `Restore agent workflow settings in <project>`
- Hint: `Replaces edited CLAUDE.md blocks and slipway-* agent files with the defaults and commits them in each feature`
- Success, 0: `No open features to restore`
- Success, 1: `Restored and committed in 1 feature`
- Success, n: `Restored and committed in <n> features`
- Partial, 0: `Could not restore or commit in these features:\n<errors>`
- Partial, 1: `Restored and committed in 1 feature. Could not restore or commit in these features:\n<errors>`
- Partial, n: `Restored and committed in <n> features. Could not restore or commit in these features:\n<errors>`

## Result

Done. The Instructions tab, the tabs and `config.json`'s `instructions` are gone, with `get_instructions` / `set_instructions`; an old `instructions` key still loads. The new `restore_workflow` command and **Restore agent workflow settings in <project>** button restore every open feature of the open project; the button is removed with the command field when the repos folder changes. `.create label.check` was replaced by `#restore-workflow { justify-self: start; }`, and the `.create.preferences textarea` selector narrowed to `#terminal-command`. The UI restore test covers full success, a partial failure (an `index.lock` in one feature) and a project with no open features; the main-worktree check asserts no `CLAUDE.md` or `.claude` there, since the fixture leaves `backlog/` untracked on main. The existing test `Remove deletes the worktree...` now waits for `.board-view.single` after switching to Archive: it failed 2 of 2 runs after this change. `the window opens at its saved size and position` failed once in a direct rerun and looks flaky; it was not changed. `cargo test` and `npm run test:ui` (56/56) pass. The Preferences layout was not checked visually.

## Review

| Where | What | Verdict | Why |
|---|---|---|---|
| `web/app.js:411` | No test covers the partial-failure branch or the 0-feature text | fixed | Extended the restore test: an `index.lock` in `Created-my-new-feature` gives `Restored and committed in 1 feature. Could not restore or commit in these features:\nmy-new-feature: restored, but not committed: ...` with an empty status line. The lock is removed in `finally`. Then the `Other` project gives `No open features to restore`, and the test goes back to `Created/first` for the tests after it. |
| `tests/ui/app.test.js:327-328` | Archive wait change is out of scope | rejected | The phase's `## Tests` requires `npm run test:ui` to pass. This test failed 2 of 2 runs after the phase change, because it read the sidebar before the archive rendered. The wait fixed it, and my first report noted the fix so the orchestrator can record it under `## Result`. I may not edit the backlog or commit, so I cannot name it in the phase file or split the commit myself. |
