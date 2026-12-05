---
status: done
---
# White label on the red confirm button

The Remove dialog's red submit button (`primary danger`) shows its label in red on red.

- `web/style.css`: in the rule `button.primary.danger, button.primary.danger:enabled:hover { background: #d23f31; }`, add `color: #fff;`. Its specificity (0,2,1) beats the later `button.danger { color: var(--danger); }` (0,1,1). Keep the `Not --danger` comment above it.
- `tests/ui/app.test.js`: in the test `Remove deletes the worktree and branch with their changes, merges nothing and opens the backlog`, after the dialog opens, assert that `getComputedStyle(document.querySelector('#create button.primary.danger')).color` is `rgb(255, 255, 255)`.
- Run `npm run test:ui`.

## Result

- `web/style.css`: the `button.primary.danger` rule sets `color: #fff`, so the Remove dialog's red submit shows a white label, also on hover.
- `tests/ui/app.test.js`: the Remove test asserts the submit's computed color is `rgb(255, 255, 255)`.
- `npm run test:ui`: 56/56 pass. Checked on WebKitGTK only, not by eye on macOS.

## Review

| Reported | Fixed |
|---|---|
| No findings | - |
