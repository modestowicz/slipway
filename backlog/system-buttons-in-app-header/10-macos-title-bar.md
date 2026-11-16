---
status: done
---
# macOS title bar

Merge the header with the macOS title bar.

- Add `src-tauri/tauri.macos.conf.json` with the main window set to `titleBarStyle: "Overlay"`, `hiddenTitle: true` and a `trafficLightPosition` that centers the lights vertically in the 60 px header.
- In `web/app.js`, set `mac` on `document.documentElement` when `navigator.userAgent` contains `Mac`. In `web/style.css`, `.mac header` gets left padding (about 80 px) for the traffic lights.
- Add `data-tauri-drag-region="deep"` to `header` in `web/index.html`, and `core:window:allow-start-dragging` and `core:window:allow-internal-toggle-maximize` to `src-tauri/capabilities/default.json`.
- Check the narrow layout (`@media` block that makes the header static): the padding still clears the lights.

Not testable in the Linux UI tests; check on a Mac: lights position, drag, double-click zoom, full screen.
