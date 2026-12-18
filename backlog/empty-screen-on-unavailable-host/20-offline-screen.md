---
status: done
---
# Offline screen

Give the phone app clear feedback when the desktop is not reachable.

- `phone/app.js`:
  - In `load()`, the `!api.isConnected()` branch renders an offline screen instead of the bare `Connecting to the desktop…` box, keyed as today (`offline:<hash>`) so data of the same hash stays up:
    - `top()` bar titled `Slipway`, no back link.
    - State line: `Connecting to the desktop…` while `connecting`, else `Can't reach the desktop` and the last reason (small, muted).
    - Hints list: Slipway is running on the computer; the computer is awake and online (**Keep awake** in Slipway keeps it from sleeping); the phone is online.
    - **Retry now** button: resets `retries` and calls `connect()`. Disabled while connecting.
  - Keep the state current: `connect()` and `closed()` update the offline screen's state line and button when it is shown (a small `offlineState()` that updates elements in place, not a rebuild), and keep the last reason in a variable.
  - The banner stays `Desktop offline, retrying` for screens that keep their data.
  - Splash: unchanged; the 10 s backstop and the 15 s connect timeout both end on the offline screen.
- `phone/style.css`: styles for the offline screen, reusing existing classes (`.empty`, `.muted`, buttons) where they fit.
- `README.md` (Phone section): the phone app shows an offline screen with hints and **Retry now** when it cannot reach the desktop within 15 s.

## Done when

- `npm run test:phone` passes.
- With `phone/pkg` built (phase 10), serve the repo root over HTTP on `127.0.0.1` (the service worker is off only on `localhost`, so use a port and `127.0.0.1` with the service worker, or `localhost` without it), start `cargo run -p slipway-link --example test-server`, open `phone/#pair=<ticket>` in Chrome (`web-browser`, patchright) and pair. Then stop the test server and reload: within 20 s the screen shows `Can't reach the desktop` with the hints and **Retry now**; screenshot inspected. Start the test server again with the same state if it supports it, else check that **Retry now** shows `Connecting to the desktop…` and then `Can't reach the desktop` again.
- With the test server running and paired, the projects screen shows after reload (no regression).
- Real phone with the desktop app quit (user check).
- Quick look in noVNC (user check): when the implementation is done, leave Chrome on display `:99` showing the offline screen (paired, test server stopped), with the page zoomed or the window sized like a phone, and tell the user to open `$APP_SCREEN_URL`. Leave Chrome running after the phase ends; stop it only once the user has looked.

## Result

Hand-off: `phone/app.js` has `renderOffline()` (top bar `Slipway`, state line `#offline-state`, reason `#offline-reason`, hints, `#retry`) and `offlineState()`, which updates them in place from `connecting` and `offlineReason`. `connect()` and `closed()` call `offlineState()`. Once a try fails the heading stays `Can't reach the desktop` through the automatic retries, and the button shows `Connecting…` (disabled) during a try. The reason line is empty for `desktop not reachable`, since the heading says it. Root cause of the blank screen: `shownKey` started as `''`, equal to the start URL's empty hash, so `load()` rendered nothing; it (and the two resets in `renderSetup` and `renderTerminal`) is now `'none'`. Styles: `.offline` in `phone/style.css`. README Phone section updated.

- `npm run test:phone`: passed, 4 of 4.
- Offline screen in Chrome: passed, with a change to how the check ran. Chrome could not pair through the test server's local relay: a plain WebSocket from the page to it opens, but the WASM relay client closes it before it opens (not related to this feature). So the pairing came from the WASM in Node against the test server (a real key and address), stored in the app's IndexedDB, then the test server was stopped and the app reloaded at `phone/` (empty hash). Splash to 10 s, `Connecting to the desktop…` with hints and a disabled button, `Can't reach the desktop` at 17 s with the banner, then it kept retrying. Screenshot inspected. Before the `shownKey` fix the same run left `main` empty: the reported bug.
- Connected path after reload: passed with a mocked `api.js` (the test server cannot answer `list_projects` and Chrome could not reach its relay): the empty-hash start URL shows the projects screen.
- **Retry now**: passed with a mocked `api.js`: the click waits for the button to be enabled, then it shows `Connecting…` and back to `Retry now` after the failure.
- Real phone with the desktop app quit (user check): not run.
- Quick look in noVNC (user check): Chrome on `:99` is left on the offline screen (390×760, test server stopped).
