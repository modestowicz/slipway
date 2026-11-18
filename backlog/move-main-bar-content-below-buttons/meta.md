# Move main bar content below buttons

App logo and Project and Terminal inputs and New project and Repos folder buttons (whole main bar content) should be placed in one line, below main application buttons (minimize, maximize, fullscreen on Mac). Should be cross-platform solution.

## Plan

The header gets two rows. The top row is a thin title bar strip that holds only the window buttons. The second row holds the main bar content (logo, Project, Terminal, New project, Repos folder) in one line.

- Top row: `<div class="titlebar">`, the first child of `header`, 36 px high (`--titlebar-h`). On Windows and Linux it holds the existing `.window-controls` at its right end, as tall as the strip. On macOS it is empty and the native traffic lights sit over its left end.
- macOS: `trafficLightPosition` in `src-tauri/tauri.macos.conf.json` moves up to center the lights in the 36 px strip (`y` about 11). The 90 px left padding for the lights goes away: the logo is no longer beside them.
- Second row: the existing `h1` and `.toolbar` in a `.bar` row, `flex-wrap: nowrap`, logo at the left, toolbar at the right. The 162 px right padding for the window buttons goes away.
- The header stays `data-tauri-drag-region="deep"`, so both rows drag the window and double-click maximizes. It stays sticky, so the window buttons stay in view on scroll.
- `--header-h` becomes the total of both rows, so `.layout` and `.terminal` heights keep working.
- Narrow windows (the `max-width: 760px` block): the strip stays the same; the second row may wrap as today, since one line does not fit.
- Same layout on all platforms; only the strip content differs. No Rust code, no new permissions.

Out of scope: a window title text in the strip, moving the window buttons into the second row, a minimum window width.

Checked by hand on a Mac (WebKitGTK here is Linux only): the lights centered in the strip, drag, double-click zoom, full screen.
