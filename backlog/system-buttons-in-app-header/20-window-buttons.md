---
status: done
---
# Window buttons on Windows and Linux

Replace the native title bar on Windows and Linux with buttons in the header.

- Set `decorations: false` on the main window in `tauri.conf.json`. `tauri.macos.conf.json` replaces the whole `windows` array, so macOS keeps its decorations.
- In `web/index.html`, add `<div class="window-controls">` as the last child of `header`, with minimize, maximize and close buttons (inline SVG icons, `aria-label`s). Hidden on `.mac`.
- In `web/api.js`, export `minimizeWindow`, `toggleMaximizeWindow`, `closeWindow` and `onWindowResized` over `window.__TAURI__.window.getCurrentWindow()`. `web/app.js` wires the buttons and swaps the maximize icon for a restore icon from `isMaximized()` on resize.
- In `web/style.css`, style them as title bar buttons: flush to the top-right corner, full header height, no border; close turns red on hover. Remove the header's right padding when they show.
- Add `core:window:allow-minimize`, `allow-toggle-maximize` and `allow-close` to `src-tauri/capabilities/default.json`.
- UI test in `tests/ui/app.test.js`: the three buttons show, the window has no decorations (`isDecorated()` is false), and the header has `data-tauri-drag-region="deep"`. Clicking maximize toggles `isMaximized()` only if the test display has a window manager; otherwise leave it to the hand check. Do not click close (it ends the session).
- Update the README: the header is the title bar, per platform.

Check by hand on Windows and Linux: resize from the edges, window shadow, drag, double-click maximize.
