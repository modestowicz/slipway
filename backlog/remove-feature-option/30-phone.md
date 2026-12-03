---
status: done
---
# Phone: Remove

Remove from a paired phone.

- `src-tauri/src/phone.rs`: import `remove_feature`; `"remove_feature"` arm calling it (stops the terminal: an attached phone sees the exit), returns `Value::Null`.
- `phone/api.js`: `removeFeature(project, feature)`.
- `phone/route.js`: `remove` in the action group of the regex and the comment; `tests/phone/route.test.js`: `/remove` parses for an open feature, not for an archived one.
- `phone/app.js`:
  - `actions()`: a **Remove** link (`id="remove"`, `href="<featureHash>/remove"`) after Merge, always enabled.
  - `route.view === 'remove'` counts as a form (not rebuilt by change events).
  - `FORMS.remove`: `formScreen(route, 'Remove', ...)` with the same warning text as the desktop, a `primary danger` **Remove** submit. On success, or an error starting `removed, but`: `location.replace(projectHash(project))` (Back does not return to the gone feature), showing the error with `showError` in the second case. A lost connection adds `. The remove may have finished: check the backlog.`
- Docs: CONTRIBUTING phone command list and phone screens (Remove), README phone list and Security note (a paired phone can also remove features).
- Run `node --test tests/phone` and `npm run test:ui`. Phone UI has no driver tests: check the Remove screen by hand on a phone, or note it under Result as not checked.

## Result

- `src-tauri/src/phone.rs`: `remove_feature` allowed from a phone (calls the desktop command, so the terminal stops and the `removed, but` prefix applies).
- `phone/api.js`: `removeFeature`. `phone/route.js`: `/remove` for open features only; `tests/phone/route.test.js` covers it.
- `phone/app.js`: the Merge form became `endForm(route, {verb, question, blocker, call, partial, done, where})`, shared by `FORMS.merge` (goes to the archive) and `FORMS.remove` (desktop's warning text, `primary danger` **Remove**, goes to the project's backlog with `location.replace`). A `removed, but` error goes there too and shows with `showError`; a lost connection adds `. The remove may have finished: check the backlog.` **Remove** link `#remove` after Merge, always enabled. `remove` counts as a form. The phone's Merge text now mentions the branch, as on the desktop.
- Docs: README phone list and Security note, CONTRIBUTING phone commands and screens.
- `cargo test`, `npm run test:phone` (the plan's `node --test tests/phone` finds no tests) and `npm run test:ui` (55 tests) pass. The phone Remove screen was not checked by hand.

## Review

| Reported | Fixed |
|---|---|
| CONTRIBUTING phone screens: "**Edit description** (...) and **Merge** (...) and **Remove**" | Yes: a comma instead of the first "and" |
| Remove does not check the worktree is on the feature branch, so a branch switched to inside the worktree is left behind | No: its commits survive on that branch, and its uncommitted changes are lost as the confirmation warns; Remove still deletes the feature's branch as intended |
| Desktop: a `merged, but` / `removed, but` error navigates even when the dialog was closed meanwhile | Yes: then it only reloads and shows the error, like the phone |
| The worktree error's hint says `git worktree remove`, which refuses a dirty worktree after a forced remove, and does not mention the branch | Yes: the hint repeats the command with `--force` when forced and adds `git branch -D <name>` |
| `terminal::stop` kills only the direct child, so a process it started may keep running after `--force` deletes the worktree | No: Merge stops the terminal the same way already; a process-group kill is a separate change |
