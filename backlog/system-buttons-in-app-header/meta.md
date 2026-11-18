# System buttons in app header

I would like to have system application buttons for the app to be incorporated into main app header. Should be cross platform solution.

## Plan

The header becomes the window's title bar: no native title bar above it, the window buttons inside it, and the header's empty space drags the window.

- macOS: keep the native traffic lights, drawn over the header (`titleBarStyle: "Overlay"`, `hiddenTitle`, `trafficLightPosition`). The header gets left padding so the logo clears them. Native buttons keep full-screen, zoom-on-hover and window tiling.
- Windows and Linux: `decorations: false`, and minimize, maximize/restore and close buttons drawn by the app at the right end of the header, calling the Tauri window API.
- `tauri.conf.json` turns decorations off; `src-tauri/tauri.macos.conf.json`, which Tauri merges over it, replaces the window settings on macOS. No Rust code.
- Dragging: `data-tauri-drag-region="deep"` on the header, so its whole subtree drags except buttons, inputs, selects and labels. Double-click maximizes.
- The web page learns the platform from `navigator.userAgent` and sets a class on `<html>`, so CSS shows the right layout. No OS plugin.
- New permissions in `capabilities/default.json`: `core:window:allow-start-dragging`, `allow-minimize`, `allow-toggle-maximize`, `allow-close` (`is-maximized` and `internal-toggle-maximize` are already in `core:default`).

Out of scope: a custom menu bar, Windows 11 snap layouts on hover of the maximize button (lost without native decorations), a title bar on the narrow-window layout other than the same header.

Checked by hand on the real platforms (WebKitGTK here is Linux only): traffic light position on macOS, resizing from the window edges and the shadow on undecorated Windows and Linux windows, drag and double-click under each window manager.
