---
status: done
---
# Phone PWA

The phone app in `phone/`: install, pairing, projects and features, new feature, full-screen terminal. Plain ES modules, no build step besides the WASM.

- Shared code: move from `web/app.js` into `web/shared.js` (imported by both apps): `STATUSES`, `LABELS`, `h`, `escape`, the `marked` setup and `markdown()`, `slugify`. The desktop's behavior does not change; its UI tests cover it.
- Files (`phone/`): `index.html`, `app.js`, `api.js` (the only module that talks to the WASM session; same function names as `web/api.js` where they exist), `style.css`, `manifest.webmanifest`, `sw.js`, icons. Vendored libraries from `../web/vendor/` (xterm, fit addon, marked). New vendored `web/vendor/jsqr/` (jsQR from npm, version in `VERSIONS`, not edited) for scanning: iOS Safari has no `BarcodeDetector`.
- Manifest: name `Slipway`, `display: standalone`, `start_url: "./"`, `scope: "./"`, theme colors from the desktop style, icons 192 and 512 PNG plus SVG (from `web/icon.svg`; `apple-touch-icon` 180 PNG in `index.html`).
- Service worker: on install, caches the app shell (`phone/*`, the used `../web/*` files, `pkg/*`) under a cache named after a version string that the deploy writes into `sw.js`; serves from the cache, falls back to the network; deletes old caches on activate. A new deploy shows "Update available, reload" once the new worker is waiting.
- Screens (hash routes like the desktop: `#/projects/<name>`, `/features/<name>`, `/archive/<name>`, `/terminal`):
  - **Install** (opened in a browser, not standalone, nothing paired): Android: an **Install** button from `beforeinstallprompt`; iOS: "Share, then Add to Home Screen". A **Use in this browser** link continues without installing (for desktop browsers and testing).
  - **Pair** (no stored key and address): **Scan QR** (rear camera through `getUserMedia`, jsQR on video frames, stops the camera when done or left), or paste the `#pair=` URL. Device name field, prefilled `iPhone` or `Android` from the user agent. On success, stores key, desktop address and name in IndexedDB. A pairing URL opened inside the installed app (when the OS hands it over) pairs directly.
  - **Projects**: the list from `list_projects`; tapping one opens its features.
  - **Features**: **Backlog** and **Archive** tabs, features by name; **New feature**.
  - **Feature**: name, description (markdown), phases grouped by status in the desktop's order (one **Done** group for an archived feature); a phase shows name, status and its first 3 lines; tapping opens the whole phase (status, file, last change, error, description). **Terminal** button when the project has a terminal command and the feature is open.
  - **New feature**: name and description, the derived folder name shown under the name (`slugify`), errors from the desktop shown in the form; on success opens the feature.
  - **Terminal**: full screen, xterm fitted to the screen above the on-screen keyboard (`visualViewport` resize), a key row: Esc, Tab, Shift+Tab (`\x1b[Z`), Ctrl+C, arrow keys; a **Back** button that closes the terminal stream (the process keeps running). On attach the replay and the resize make the program redraw at phone size. Shows the exit note when the process ends.
- Connection: connects on start and on `visibilitychange` to visible; a banner "Desktop offline, retrying" with backoff (1, 2, 5, 10 s) while not connected; a refused hello (unpaired) clears the stored pairing and opens **Pair**; a version error shows "Update Slipway on the desktop, or reload the app". `change` events reload the current screen; `terminal_exit` marks the terminal ended.
- Safety as on the desktop: markdown renders without HTML, images or link targets (the shared `markdown()`).
- Layout: phone widths (320–430 px), safe-area insets (`env(safe-area-inset-*)`), light and dark from `prefers-color-scheme`, touch targets at least 44 px.
- Checks: `node --test` for the pure parts that are not covered by the desktop UI tests (route parsing, pairing URL parsing). By hand on a real iPhone and an Android phone, on carrier data, once phase 70 deploys it, listed with outcomes in `## Result`: install from the QR, pair from inside the app, browse, create a feature (it appears on the desktop), terminal takeover with Claude Code (redraw at phone size, then back at desktop size after typing on the desktop), key row, background and resume, unpair from the desktop while connected. Locally before the deploy: serve the repo root on `localhost` (a secure context) and use **Use in this browser** in a desktop browser on the Mac.
- README: Phone app section (install and pairing steps, what it can do), `phone/` and `web/shared.js` in the layout, jsQR in the vendored libraries, Known limits (iOS camera permission per launch in some versions, background suspension, relay latency).
- Run `npm run test:ui` (shared code moved) and the Node tests.

## Result

The phone PWA in `phone/`; `web/shared.js` holds the code both apps use. `npm run test:ui` passes (48 tests, desktop unchanged); `npm run test:phone` passes (the new route and pairing URL tests, and the WASM link test).

- **Files**: as planned, plus `phone/route.js`: the pure helpers (`parseRoute`, the hash builders, `pairTicket`, `defaultName`), so `node --test` imports them without the DOM or the WASM (`tests/phone/route.test.js`). Icons in `phone/icons/` (180, 192, 512 PNG, made with `rsvg-convert` from `web/icon.svg`; the 180 one without rounded corners, iOS rounds it); the manifest's SVG icon is `../web/icon.svg`. jsQR 1.4.0 (`dist/jsQR.js`, LICENSE) vendored in `web/vendor/jsqr/`.
- **Routes**: the planned ones, plus `#/projects/<p>/new` for **New feature** and `/phases/<file>` (encoded) for a phase; `/terminal` only for an open feature.
- **api.js**: `pair`, `connect`, `unpair` (keeps the key, so pairing again keeps the phone's identity), `isPaired`, `isConnected`, `onClose`, the five desktop commands, `onChange`, and `terminalOpen`, which resolves with the WASM terminal (`write`, `resize`, `close`, `exited`) instead of taking project and feature on each call. `onTerminalExit` is not there: `exited` resolves with the exit code, and the desktop writes the exit note into the output.
- **Connection**: a refused hello (`not paired`) or `unpaired` clears the pairing and opens **Pair** with the reason. On a lost connection the terminal reattaches after reconnecting; the screen is reset first, as the replay redraws it.
- **Service worker**: not registered on `localhost` (a `shortcut:` comment), so local edits show without a new version; the version string is `dev` until phase 70 writes one. It needs `web/` deployed next to `phone/` (phase 70).
- **Checked locally** in headless Chromium at phone size (390×844), against the debug desktop app over n0's relays: install screen with **Install** (Chromium fires `beforeinstallprompt`), **Use in this browser**, an invalid pairing URL error, pairing by pasted URL, reconnect after reload with the stored address, projects, features, feature with grouped phases (first 3 lines), phase detail, new feature (its worktree appeared in the repos folder), terminal at 46 columns with typing and the key row, the service worker caching 18 shell files. After the review fixes, checked again the same way: reconnect after reload, a stray `%` in a phase hash, a failed re-pair while paired (error, reconnects, **Cancel** back to the projects), unpair from the desktop while connected (the app goes back to the install screen, then pairs again), the terminal after pairing again, and the desktop quitting ("Desktop offline, retrying", the terminal note "Offline", another screen shows "Connecting to the desktop…"). Not checked here: camera scanning, the update banner, iOS and Android.
- **By hand on real phones (after phase 70)**: not done yet; install from the QR, pair inside the app, browse, create a feature, Claude Code terminal takeover and redraw, key row, background and resume, unpair while connected.

## Review

| Reported | Fixed |
|---|---|
| `connect()` and `pair()` race: the later `start()` can store the old desktop's address or leak a session | Yes: a counter keeps only the latest connect or pair; `start()` closes the session it replaces |
| Any `terminalOpen` rejection marks the terminal ended, also when offline | Yes: offline leaves it to reattach after reconnecting |
| A failed re-pair leaves a paired phone disconnected, stuck on the setup screen | Yes: the old address is kept until the new pairing succeeds, a failure reconnects, and **Pair** has **Cancel** when paired |
| Auto-pair and the form rebuild on every `load()` while the hash holds a ticket | Yes: the setup screen is rebuilt only when its state or hash changes (this also keeps a scan running across change events) |
| Terminal note never says "Offline" after a disconnect | Yes |
| Navigating while offline leaves the old screen up | Yes: another hash shows "Connecting to the desktop…" |
| A malformed `%` in a phase hash throws in `parseRoute` | Yes: falls back to the raw text |
| The app stays blank if IndexedDB fails; an aborted transaction hangs | Yes: the error shows and the app opens **Pair**; `onabort` rejects |
| `escape` missing from web/app.js (from code-review) | No: app.js no longer uses it |
| `closed` runs twice for one failure (from code-review) | No: `connect` either rejects without a session or resolves |
