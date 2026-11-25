---
status: done
---
# Collapsed description

Collapse the feature description to 4 lines, with a toggle to expand it.

## `web/app.js`

- `const descriptionShown = new Map();` next to `savedPhases`: `<tab>:<project>/<feature>` to the expanded state set in this session. It wins over `feature.description_expanded` from the backend, since a save may not be in the config yet (same reason as `savedPhases`).
- Add `description_expanded` to the keys `load` leaves out of `loadedKey`: saving it changes nothing on screen.
- In `renderBoard`, replace `markdown(feature.description)` with `renderDescription(project.name, feature.name, feature.description)`, still only when the terminal is not shown.
- `renderDescription(projectName, featureName, text)` returns a `.description-box` holding:
  - `markdown(text, 'feature-description')`, with class `collapsed` unless the feature is expanded;
  - a `button.description-toggle` (`type: button`, `hidden` at first), its label `Show more` or `Show less`, `aria-expanded` matching, and the chevron as an inline SVG like `.back`'s. Its click flips the state in `descriptionShown`, updates the class, label and `aria-expanded` in place, without a full render, and on the Backlog tab saves it with `saveView(api.setDescriptionExpanded(...))`. The Archive tab saves nothing.
- Toggle visibility: a `ResizeObserver` on the markdown element sets `button.hidden = !expanded && scrollHeight <= clientHeight + 1`. When expanded, the button always shows. The callback calls `disconnect()` once the element is no longer connected, since each render replaces it.

## `web/style.css`

- `.feature-head .markdown.collapsed { display: -webkit-box; -webkit-box-orient: vertical; -webkit-line-clamp: 4; overflow: hidden; }`; check that a description starting with a code block or heading still cuts at 4 lines.
- `.description-toggle`: no border, no background, no shadow, `var(--accent)` text, 13px, `padding: 2px 0`, `margin-top: 4px`, inline-flex with the chevron (12px, `stroke: currentColor`), rotated 180° when `aria-expanded=true`. Hover: underline, not the button hover background.

## Tests (`tests/ui/app.test.js`)

- A long feature description (10 lines): the description's height is at most 4 line heights and the toggle shows **Show more**; clicking it shows the whole description and **Show less**; a `change` re-render keeps it expanded; switching to another feature and back keeps it expanded; `config.json` has the feature in `views.Example.expanded` (`untilConfig`); clicking again collapses and removes it.
- A feature listed in `expanded` in the config before it is first opened shows expanded.
- A short (1 line) description shows no toggle.

## README

- In the app section, after "its description and a board of its phases": the description shows its first 4 lines, with **Show more** / **Show less** when it is longer; an open feature keeps the choice across restarts, a merged one until the app restarts.

## Result

- `web/app.js`: `renderDescription` wraps the feature description in `.description-box` with a `.description-toggle` (label, `aria-expanded`, chevron SVG). The state lives in `descriptionShown`, wins over `feature.description_expanded`, and is saved with `api.setDescriptionExpanded` on the Backlog tab only. A `ResizeObserver` hides the toggle when the collapsed text fits and disconnects once the element is replaced. `description_expanded` is left out of `loadedKey`.
- `web/style.css`: `.feature-head .markdown.collapsed` clamps to 4 lines; `.description-toggle` is a borderless accent link-style button, `[hidden]` kept hidden over its `inline-flex`, chevron rotated when expanded.
- A description starting with a code block cuts at 4 code lines, plus the `pre` box's own padding and border; one starting with a heading cuts at the heading and 3 lines.
- Tests: short description without toggle; long one clamped, expanded across a re-render and a feature switch, saved to and removed from `views.Example.expanded`; code block and heading starts; a config with `expanded` opens expanded after a reload.
- README: the app section describes the collapsed description.
- `npm run test:ui`: 49 pass.

## Review

| Reported | Fixed |
|---|---|
| `descriptionShown` key has no tab, so a merged and a recreated open feature with the same name share the session state | Yes: keyed `<tab>:<project>/<feature>`, like `phaseKey` |
| A description starting with a table may not be clamped, since `-webkit-line-clamp` counts line boxes | No: not seen, and cards clamp the same way; a `max-height` needs `lh` support checked in WebKitGTK |
| Quick toggle clicks can save out of order | No: same as `setOpenPhase`, low risk |
| `descriptionShown` is not cleared when a feature closes | No: same as `savedPhases`, edge case |
| `renderDescription` reads `state.feature` while taking names as arguments | No: style only |
