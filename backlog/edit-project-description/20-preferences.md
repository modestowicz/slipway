---
status: done
---
# Preferences field

Edit the open project's description in **Preferences** (`openPreferences` in `web/app.js`).

- When a project is open, add a `Description of <project>` label with a textarea (`id: 'project-description'`, `name: 'description'`, `rows: 6`, not required), prefilled with `state.project.description`, after the terminal command field.
- **Save**: when the text differs from the saved one, call `api.setProjectDescription(project, value)` (next to `setTerminalCommand`), then `load()`. Errors show in the form, as for the command.
- **Change** of the repos folder removes the field, as it does the command field and restore button.
- Keep the existing terminal command behavior unchanged.

UI test in `tests/ui/app.test.js`, self-contained (it navigates to the project first, so it runs alone): open Preferences, check the textarea holds the project's description, set a new one and Save; the dialog closes, `backlog/meta.md` in the main worktree has the new text, and `git log -1 --format=%s` there is `Update project description`. Reopen Preferences: the textarea holds the new text.

`README.md`: say that **Preferences** edits the open project's description, committed to `main` as `Update project description`.

## Done when

- `npm run tauri build -- --debug --no-bundle && node --test --test-concurrency=1 --test-name-pattern "project description" tests/ui/app.test.js` passes (stop any `tauri dev` and `tauri-driver` first).
- The existing Preferences tests pass: the same command with `--test-name-pattern "Preferences"`.
- `npm run test:web` passes.

## Result

Hand-off: `openPreferences` in `web/app.js` has the `project-description` textarea (`Description of <project>`) after the terminal command; **Save** calls `api.setProjectDescription` when the text changed, then `load()`. **Change** of the repos folder removes it. `set_project_description` in core now runs `git add -- backlog/meta.md` before the commit: a commit with a pathspec refuses an untracked file (the UI fixture's `meta.md` is untracked). New UI test: `Preferences edits the project description and commits it on main` in `tests/ui/app.test.js`, on the `Other` project; it sets a repos folder when run alone, restores the empty description and returns to `Created/first` when that exists. `README.md` Preferences section updated.

- New UI test with `--test-name-pattern "project description"`: passed (alone).
- Existing Preferences tests with `--test-name-pattern "Preferences"`: fail when run alone, because they depend on the state earlier tests create (for example the `Created` project). Ran the full UI suite instead (`node --test --test-concurrency=1 tests/ui/*.test.js`): 64 passed, 0 failed.
- `npm run test:web`: passed (5).
- `cargo test`: passed after the `git add` change.
