---
status: done
---
# Full width content

Make the feature description, the archive board and the phase details text take the whole width of the main area.

## Changes

`web/style.css`:

- `.feature-head .markdown`: remove `max-width: 900px;`. Keep the other properties.
- `.board-view.single { max-width: 900px; }`: delete the rule and the comment above it (`/* A merged feature's one Done column would otherwise span the whole main area. */`). Keep the `single` class in `web/app.js` (`renderBoard`): the UI tests select `.board-view.single`.
- `.detail .form-error, .detail .description, .detail .muted`: remove `max-width: 900px;`, keep the margin.

No change to `README.md` or `CONTRIBUTING.md`: they do not mention the width.

## Tests

In `tests/ui/app.test.js`, add one test after `an archived phase opens its details with status Done` (the archive feature `old-feature` is shown there):

- Set the window to 1600x900 with `wd('POST', `/session/${session}/window/rect`, { width: 1600, height: 900 })`, so `#content` is wider than 900px. Wait until the layout has the new width.
- Assert that the right edges (`getBoundingClientRect().right`, rounded) of `.feature-head .markdown` and `.board-view` equal the right edge of `#content` less its right padding (`getComputedStyle(content).paddingRight`).
- Open the first card, and assert the same for `.detail .description`'s right edge against `.detail`'s right edge less its right padding. Close it with `.back`.
- Restore the window to 1200x800 in a `finally`, as the other tests that resize do.

Fixtures: `old-feature`'s `meta.md` is `Old feature`, so its description exists. Its phase `First` has no body, so `.detail .description` may be missing: give it one in the fixture setup (`phase('done', 'First', 'First step')`) and check that no other test depends on its empty body.

Run `npm run test:ui` (stop any `npm run tauri dev` and `tauri-driver` first).

## Result

Implemented by the orchestrator, as asked by the user.

- `web/style.css`: removed the 900px caps on `.feature-head .markdown` and `.detail .form-error, .detail .description, .detail .muted`, and deleted the `.board-view.single` rule with its comment. The `single` class stays in `web/app.js`.
- `tests/ui/app.test.js`: `old-feature`'s phase `First` now has the body `First step`. New test `in a wide window, the description, the archive board and the phase details fill the main area`: at 1600x900, the description and the board end at the right edge of `#content`'s content box, and the phase details description at the right edge of `.detail`'s content box (less its 1px border). The window goes back to 1200x800 after.
- `npm run test:ui`: 57 tests pass.

## Review

| Where | What | Verdict | Why |
|---|---|---|---|
| `tests/ui/app.test.js:466-467` | A fixed 500ms sleep waits for the panel to grow, but the grow is a `clip-path` transition | fixed | `clip-path` does not change the layout box. Removed the sleep and its comment. `npm run test:ui` still passes (57). |
