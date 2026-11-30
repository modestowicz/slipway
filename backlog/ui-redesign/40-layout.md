---
status: done
---
# Layout

The approved layout: full-height sidebar with the brand and project picker, and the main area's top row as the title bar.

## Markup (`web/index.html`)

- Remove `<header>` and its `.bar` / `.toolbar`. The body becomes the `.layout` with `#sidebar` and `#main`.
- Sidebar static part: a top row (`data-tauri-drag-region`) with the brand (`<h1>` with the logo at 28px and "Slipway"), a project row with `#project-select` and an icon button `#new-project` (`aria-label="New project"`, `title` too), then the dynamic part rendered by `renderSidebar()` (tabs, **New feature**, feature list), then the the sliders icon button `#preferences` (`aria-label="Preferences"`, `title` with the shortcut) at the right end of the sidebar's top row. `#preferences` is added in this phase but opens the current instructions dialog until phase 50; `#repo-dir` and `#instructions` stay reachable from the first-run state and that dialog until then.
- Main: a top row (`.main-bar`, `data-tauri-drag-region="deep"`) that holds the feature title, the view switch and, at its right end, `.window-controls` (moved here from the header, same ids). `renderBoard()` puts the title and switch into this row; the path, description, actions and board stay below it.
- Terminal command input: stays until phase 50, moved from the header into the sidebar's project row area, hidden by `renderHeader()` rules as now.

## Platforms

- macOS (`.mac`): the sidebar's top row is the traffic lights row; the brand goes in its own row below. Adjust `trafficLightPosition` in `src-tauri/tauri.macos.conf.json` so the lights sit centered in the sidebar's top row with the left padding of the mockup. `.window-controls` stays hidden.
- Windows and Linux: brand in the sidebar's top row; `.window-controls` at the right end of `.main-bar`, its height the same as the sidebar's top row so they line up.
- Drag: both top rows are drag regions; double-click maximizes (`app.js` handles the existing header's double-click: move the handler to the new rows). Interactive children (select, buttons, the view switch) must not start a drag.
- `--titlebar-h`, `--bar-h` and `--header-h` in `style.css` replaced by one `--titlebar-h`; anything sticky that used `--header-h` (the board columns, the phase panel, the terminal height) recomputed against the new top row. The sidebar and `.main-bar` stay in place while the main area scrolls.
- The error banner (`#error`) moves to the top of `#main`, under `.main-bar`.

## Code (`web/app.js`)

- Feature status dot in the sidebar list (approved in the mockup): blocked if any phase is blocked or has an error, else in progress if any is, done if all are done, else todo; `role="img"` with the status as `aria-label` and `title`. Archive items get no dot.
- `renderHeader()` keeps filling the project select, now in the sidebar. The sidebar is shown without a project only for the brand, the select (disabled) and the Preferences button; the first-run state stays in `#main`.
- `render()` focus restore: check that the moved elements still get their focus back.
- Narrow windows: the sidebar keeps its 260px; `.main-bar` truncates the title with an ellipsis instead of wrapping.

## Tests (`tests/ui/app.test.js`)

- Replace "the logo is at the left end of the title bar..." with: the logo is in the sidebar's top row, at least 24px high, and its top is within the row; the window buttons are at the right end of `.main-bar`.
- Replace "the main bar is one line below the window buttons" with: `#project-select` and `#new-project` are in `#sidebar`, centered on one line; the feature title and `.window-controls` are centered on one line.
- All other tests pass with the same ids.

## Docs

README "Header" section becomes "Window and sidebar" describing the new places; README "Sidebar" updated. CONTRIBUTING unchanged unless the layout description mentions the header.

Check on display `:99` (Linux) against `mockup-linux.png`. macOS traffic light position needs a check on a Mac: flag it in `## Result`.

## Result

- `web/index.html`: no `<header>`. `#sidebar` is static now: `.sidebar-top` (brand, `#preferences`), `.project-row` (`#project-select` with `aria-label="Project"`, `#new-project` as a `+` icon button), the terminal command field, `#sidebar-body` (filled by `renderSidebar()`), and `.sidebar-foot` with `#instructions` and `#repo-dir` until phase 50. `#main` holds `.main-bar` (`#main-title`, `.window-controls`), `#error` and `#content`. Both top rows are `data-tauri-drag-region="deep"`: Tauri's drag script skips buttons, selects and inputs and maximizes on double-click itself, so `app.js` had no double-click handler to move.
- `web/style.css`: one `--titlebar-h` (52px, the mockup's). The page scrolls; the sidebar (`position: sticky`, 100vh, only `#sidebar-body` scrolls in it) and `.main-bar` (sticky) stay in place. The narrow layout no longer stacks the sidebar: it keeps its 260px and the title truncates with an ellipsis. The error banner is fixed under `.main-bar`, over the content, instead of at the bottom. The terminal height is the window less the main bar and 100px.
- `web/app.js`: on macOS the brand moves into a `.brand-row` (also a drag region) below the traffic lights row. `#preferences` gets its shortcut in `title` and opens the instructions dialog until phase 50. `renderBoard()` puts the title (with a `title` attribute for the cut text) and the view switch into `#main-title`. Sidebar: **New feature** is a full-width primary button with a `+` icon above a "Features" label, and each open feature gets the status dot (an invalid `meta.md` counts as blocked too); the path is cut with an ellipsis and shown in full on hover. `render()` also refocuses a rebuilt element by its id (view switch, **New feature**, **Edit description**, **Merge**) when the same feature is still shown.
- `src-tauri/src/main.rs`: `list_features` adds `phases: [{status, error}]` for the dot; CONTRIBUTING updated.
- `src-tauri/tauri.macos.conf.json`: unchanged. Per tao 0.37's `inset_traffic_lights`, `y` sets the title bar container's height (button height + `y`), so the existing `{x: 18, y: 21}` should center the lights in the 52px row with the mockup's 18px left padding, but this depends on the buttons' native frame. **Needs a check on a Mac**, along with the brand row and the drag regions.
- Tests: the title bar, logo and main bar tests replaced as planned; the narrow window test now grows `#content` and checks that the sidebar stays at the top too; `.feature-head h2` became `.main-bar h2`; the first-run test looks for `.empty button` (the window buttons are now in `main`); the dots of the sample features are checked. `npm run test:ui`: 49 pass. `cargo test` passes.
- Checked on `:99` (Linux) against `mockup-linux.png`, light and dark, 1200px and 720px wide, board and terminal. A path that wraps to two lines makes the terminal view scroll by a few pixels, as before.

## Review

| Reported | Fixed |
|---|---|
| The sidebar scrolls as a whole: its top row and the macOS brand row leave the view | Yes: only `#sidebar-body` scrolls |
| Focus restored by id can land on **Edit description** or **Merge** of another feature | Yes: only when the same feature is shown |
| The sticky error banner pushes the board down while it shows | Yes: fixed under `.main-bar`, over the content |
| The terminal height's 100px is a guess and can overflow | No: same approach as before (it was 300px); a wrapped path scrolls a few pixels, noted in Result |
| A feature with an invalid `meta.md` gets a To do dot | Yes: counts as blocked, like `mergeBlocker()`; test and README updated |
| Cut-off worktree paths in the sidebar cannot be read | Yes: `title` on the path |
| The Preferences tooltip names a shortcut that does nothing yet | No: the shortcut comes in phase 50 |
