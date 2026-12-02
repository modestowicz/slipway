---
status: done
---
# Instant navigation with skeletons

Switching tabs (Backlog / Archive) or opening any screen waits for the desktop's reply over the relay before anything changes, so the app looks frozen. Show the new screen at once, with a skeleton for its content.

## Phone app (`phone/app.js`)

- In `load()`, when connected and the hash differs from the shown one (`shownKey.split('\n')[0] !== location.hash`), render the route's skeleton before `await fetchData(route)`, and set `shownKey` to `${location.hash}\n` so the data render replaces it.
- `SKELETONS[view](route)` per view, built from what the route already knows:
  - `projects`: the top bar and 3 list rows.
  - `features`: the top bar (project name), the **Backlog** / **Archive** tabs with the route's tab selected, **New feature** on the backlog, 4 list rows.
  - `feature`: the top bar (title from the route's folder name until the data comes), 3 text lines, 3 cards.
  - `phase`: the top bar, a meta line and 5 text lines.
- Skeleton rows are plain `div`s with a `skeleton` class, `aria-hidden`; the screen gets `aria-busy="true"`.
- A change event on the same hash keeps today's behavior (no skeleton, the content updates in place).
- Load failure while a skeleton shows: keep the error banner as today, and replace the skeleton with an `empty` paragraph `Could not load: <error>` so it does not shimmer forever.

## Styles (`phone/style.css`)

- `.skeleton`: `var(--surface)` block, `border-radius`, a shimmer animation; no animation under `prefers-reduced-motion: reduce`.

## Tests and docs

- No pure logic to test: check by hand against the test server (`cargo run -p slipway-link --example test-server`) with the browser's network throttled.
- CONTRIBUTING.md, Phone app: one line on skeletons.

## Result

- `load()` renders `SKELETONS[route.view](route)` when connected and the hash is not the shown one, with `aria-busy="true"` on `main`, then the data replaces it through the new `render()` helper (also used for data screens).
- Skeletons: projects (top bar, 3 rows), features (top bar, tabs with the route's tab, **New feature** on the backlog, 4 rows), feature (top bar with the folder name, 3 lines, 3 blocks), phase (top bar with the phase file name, a meta line, 5 lines). `tabs()` and `newButton()` are shared by the skeleton and the real features screen.
- A load error while the skeleton shows removes the skeleton and adds `Could not load: <error>`, next to the error banner.
- `.skeleton` in `phone/style.css`: `var(--surface)` with the border shadow and an opacity pulse, none under `prefers-reduced-motion: reduce`.
- Checked in WebKit (MiniBrowser over WebKitWebDriver) against a mock `api.js` with a 3 s delay: skeletons on the archive tab, feature and phase; the error case; a change event on the same hash shows no skeleton.

## Review

| Reported | Fixed |
|---|---|
| `aria-busy` stays on `main` when leaving a loading screen for New feature, the terminal or setup | Yes: `load()` clears it when the hash is not the shown one |
| No skeleton on the first load after connecting: the offline placeholder used the hash's own key | Yes: the placeholder's key is `offline:<hash>` |
| Projects skeleton has no `.brand` row, so the header jumps | No: phase 20 removes the brand row |
| Skeletons use the folder name where the screens use the feature's title | No: the route has no title; the spec accepts it |
| Phase skeleton leaves an empty `h1` (only an `aria-hidden` child), and empty after a load error | Yes: the title is the phase's file name until the data comes |
| Skeleton rows and lines spaced by `main`'s 14 px gap, unlike the real content | Yes: each group is in a `.skeletons` column with an 8 px gap |
| Title skeleton shorter than the real `h1` line | Yes: no title skeleton any more |
| Offline and skeleton branches repeat the hash check | No: cleanup only, they set different keys now |
