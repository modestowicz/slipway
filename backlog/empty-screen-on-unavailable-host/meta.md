# Empty screen on unavailable host

When the desktop app is not available, the phone app shows blank screen after a period of showing the icon with „connecting” label. We should have a feedback in place to let the user know the desktop app is not reachable.

## Decisions

- Cause, found while implementing: the installed app opens with an empty hash, and `shownKey` started as `''`, which matched it. So `load()` took the empty screen for one already shown and rendered nothing: after the splash's 10 s backstop the screen was blank. iroh's own dial gives up after 30 s (`timed out`), so the banner came later, over a blank screen. `shownKey` now starts as `none`.
- `Client::connect` in `slipway-link` gets a 15 s timeout over the dial and the hello, with `n0_future::time::timeout` (works natively and in WASM; `n0-future` is already in `Cargo.lock` through iroh). The timeout is in Rust, not in JS, so the WASM closes the phone's endpoint on timeout and a reconnect does not compete with a stalled one.
- The timeout error is `desktop not reachable`. The phone app treats it like any other offline reason: banner, then retry with the existing backoff (1, 2, 5, 10 s).
- The phone app replaces the bare `Connecting to the desktop…` box with an offline screen, shown while paired, not connected and no screen data is up. Copy as reworked in phase 30: `Connecting to your computer…`, then `Can't reach your computer`, `Please check that:` and the hints, no raw error reasons. Plain text like a feature description (no panel, no button): the banner says it keeps trying.
- A screen that already shows data keeps it while offline, with the banner, as today.
- No protocol change: `VERSION` in `slipway-link` stays.

## User checks

- On a real phone with the installed app, quit Slipway on the desktop and open the app: the splash, then the offline screen with `Can't reach the desktop` within about 15 s. Start Slipway: the app connects on its own or with **Retry now**, and shows the projects.
- When the implementation is done, look at the offline screen in noVNC (`$APP_SCREEN_URL`): Chrome on `:99` shows it with the test server stopped.
