---
status: done
---
# Foldable description

Fold the feature description on the phone's feature screen, with the desktop's toggle moved into shared code.

## `web/shared.js`

- New `export function foldable(body, expanded, onToggle)`: the toggle part of the desktop's `renderDescription`, moved without behavior change. It takes the markdown element and the start state and returns the `.description-box` with `body` and the `button.description-toggle` (`type: button`, `hidden` at first, label span, chevron SVG, `aria-expanded`). A click flips the state, updates in place, and calls `onToggle(expanded)`. The `ResizeObserver` that rechecks the overflow and disconnects once `body` is gone comes along.
- The collapsed class stays `collapsed`; each app's CSS clamps it.

## `web/app.js`

- `renderDescription` keeps its key, `descriptionShown` and the start state from `state.feature.description_expanded`. It returns `foldable(markdown(text, 'feature-description'), expanded, e => { descriptionShown.set(key, e); if (state.tab === 'board') saveView(api.setDescriptionExpanded(projectName, featureName, e)); })`.

## `phone/app.js`

- `const descriptionShown = new Map();` next to `titles`: `<archived|open>:<project>/<feature>` to the state toggled in this session. Missing means collapsed; `feature.description_expanded` is not read.
- In `SCREENS.feature`, replace `markdown(feature.description)` with `foldable(markdown(feature.description, 'feature-description'), shown, e => descriptionShown.set(key, e))`.
- Import `foldable` from `../web/shared.js`.

## `phone/style.css`

- `.markdown.feature-description.collapsed { display: -webkit-box; -webkit-box-orient: vertical; -webkit-line-clamp: 4; overflow: hidden; }`.
- `.description-toggle`: copy the desktop rules, adjusted to the phone's `button` base (line 87): no background, no `box-shadow`, `var(--accent)` text, 13 px, `padding: 2px 0`, `margin-top: 4px`, `justify-content: flex-start`, `:active` without the `var(--hover)` background. `[hidden]` must win over its `inline-flex`. The chevron rotates 180° when `aria-expanded="true"`.
- Touch target: keep at least 32 px tall (padding), since it sits in the scrolled content.

## Tests and checks

- `npm run test:ui`: the existing collapsed description tests cover the desktop after the move; all must pass unchanged.
- The phone has no UI tests. Check by hand in WebKit (MiniBrowser over WebKitWebDriver, against a mock `api.js`, as in `new-design-for-phone-app`) at 320 px: a 10-line description shows 4 lines and **Show more**; expanding shows all of it and **Show less**; a `change` re-render and a visit to a phase and back keep it expanded; a reload starts collapsed; a 1-line description has no toggle; an Archive feature folds too; a feature saved expanded on the desktop still opens collapsed on the phone.
- `npm run test:phone` still passes.

## Docs

- README, Phone section: the phone app's feature description is cut at 4 lines with **Show more** / **Show less**, like the desktop. The phone keeps the choice until the app reloads and does not use or change the desktop's saved state.

## Result

- `web/shared.js`: `foldable(body, expanded, onToggle)`, the desktop toggle moved without behavior change (label, chevron SVG, `aria-expanded`, `collapsed` class, `ResizeObserver` overflow check).
- `web/app.js`: `renderDescription` keeps its key, start state and saving, and calls `foldable`.
- `phone/app.js`: `descriptionShown` map keyed `<archived|open>:<project>/<feature>`, missing means collapsed; `description()` wraps `markdown(..., 'feature-description')` in `foldable` on the feature screen. `description_expanded` is not read.
- `phone/style.css`: `.markdown.feature-description.collapsed` clamps to 4 lines; `.description-toggle` is a left-aligned accent link-style button over the phone's `button` base, 32 px tall, `[hidden]` kept hidden, chevron rotated when expanded.
- README, Phone section: the phone's folding and its own state.
- `npm run test:ui`: 53 pass, also after the review fixes. `npm run test:phone`: pass (WASM test skipped, as before).
- Checked in WebKit (MiniBrowser over WebKitWebDriver) against a mock `api.js`: a 10-line description shows 4 lines and **Show more**, though the mock says `description_expanded: true`; expanding shows all and **Show less**; a `change` re-render and a phase visit and back keep it; the Archive feature starts collapsed on its own; a 1-line description has no toggle; a reload starts collapsed. The MiniBrowser window would not go below 447 px, so 320 px was not checked; dark theme not checked by eye (theme tokens only).

## Review

| Reported | Fixed |
|---|---|
| A description starting with a table may not fold, since the phone's tables are `display: block` with their own scroll | No: checked in WebKit, it folds and shows the toggle, but cuts after the first row (28 px) instead of 4 lines; acceptable |
| The `ResizeObserver` disconnects only on a callback after the element is gone, so quick re-renders may leave observers | No: moved unchanged from the desktop; an observer fires once when its element is detached from the layout |
| The `open:` key is not cleared on merge, so a new feature with the same folder name opens expanded | No: edge case, same as the desktop's `descriptionShown` |
| CONTRIBUTING does not mention the folding or `foldable()` | Yes |
| `description()` shares its name with local `description` textareas | Yes: renamed `foldedDescription` |
| The toggle's 32 px touch target is under the phone's 44 px rule | Yes: the base `button` 44 px `min-height` is kept |
| **Show less** stays visible when the expanded text would fit in 4 lines | No: desktop behavior, kept so the state stays visible |
| Toggle CSS copied between `web/style.css` and `phone/style.css` | No: the phone does not load the desktop stylesheet; tokens are already copied the same way |
| `has() ? get() : …` can be `get() ?? …` | Yes |
