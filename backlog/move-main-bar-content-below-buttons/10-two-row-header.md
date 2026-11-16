---
status: done
---
# Two-row header

Move the main bar content below the window buttons.

- `web/index.html`: wrap `.window-controls` in `<div class="titlebar">` as the first child of `header`, and wrap `h1` and `.toolbar` in `<div class="bar">`.
- `web/style.css`: `header` becomes a column (`display: block` or `flex-direction: column`) with no padding; `.titlebar` is `height: var(--titlebar-h)` (36 px), `.bar` is the old row (`display: flex`, `align-items: center`, `gap`, `padding: 10px 24px`, `flex-wrap: nowrap`). `--header-h` = `--titlebar-h` + the bar height. `.window-controls` goes into the strip's flow at its right end (or stays absolute with `height: var(--titlebar-h)`). Drop `.mac header { padding-left }` and `html:not(.mac) header { padding-right }`. In the `max-width: 760px` block, move the header padding rule to `.bar` and let it wrap.
- `src-tauri/tauri.macos.conf.json`: `trafficLightPosition.y` to center the lights in 36 px (about 11).
- UI tests in `tests/ui/app.test.js`: at 1200 px, the window buttons' bottom is at or above the top of `h1` and of `.toolbar`, and `h1`, `#project-select`, `#terminal-command`, `#new-project` and `#repo-dir` share one line (their vertical centers match within a few px). Keep the narrow-window scroll test.
- Update the README header paragraph: window buttons in a strip on top, the main bar below.

Check on a Mac: lights centered in the strip and clear of the logo, drag from both rows.
