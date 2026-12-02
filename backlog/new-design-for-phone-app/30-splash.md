---
status: done
---
# Splash screen at cold start

At cold start the app loads the scripts and the WASM, then connects through the relay, which takes seconds. Show a splash until then.

## `phone/index.html`

- Add `<div id="splash" role="status">` as the first child of `body`: `img` `icons/icon-192.png` (already in the service worker's shell), `Slipway`, and `<small id="splash-status">Loading…</small>`.
- Its CSS is in `style.css` (already loaded in `<head>` before the body renders): fixed, full viewport, `var(--bg)`, centered column, safe areas. The splash colors follow `prefers-color-scheme` through the existing tokens.

## `phone/app.js`

- `hideSplash()`: removes `#splash` (once).
- Set the status text to `Connecting to the desktop…` before the first `connect()` when paired.
- Call `hideSplash()` when:
  - the first `connect()` resolves or fails (the screen behind it then shows data, a skeleton or the offline banner), or
  - `renderSetup()` / `renderInstall()` render (not paired), or
  - `isPaired()` fails.
- A short fade-out (150 ms opacity transition, none under `prefers-reduced-motion`), then remove.

## Manifest

- Check `manifest.webmanifest` has `background_color` and `theme_color` matching `--bg` (Android's own splash uses them), so the system splash and ours do not flash different colors.

## Tests and docs

- Check by hand: cold start paired (splash until connected), unpaired (straight to install or pairing), desktop offline (splash leaves after the first failed attempt, banner shows).
- README Phone section: one line; CONTRIBUTING.md, Phone app: the splash and when it hides.

## Result

- `phone/index.html`: `#splash` is the first child of `body`: icon, `Slipway`, `#splash-status` (`role="status"`, `Loading…`). The vendor scripts in `<head>` are now `defer` (order kept, before the `app.js` module), so they no longer block the splash. Its CSS is at the end of `phone/style.css`: fixed, full viewport, `var(--bg)`, centered column, safe-area padding, 150 ms opacity fade (none under reduced motion).
- `phone/app.js`: `hideSplash()` adds `.hide` and removes the element after the fade (at once under reduced motion); it runs once. Called in `connect()`'s `finally` (first attempt resolved or failed, after `closed()` is awaited), after 10 s as a backstop, and at the start of `renderSetup()` (which also renders the install screen). A failed `isPaired()` leaves `paired` false, so `load()` renders setup and hides it. The status reads `Connecting to the desktop…` before the first `connect()` when paired.
- `manifest.webmanifest`: unchanged. `background_color` already is the light `--bg`; the manifest has no dark variant, so Android's system splash stays light in dark mode.
- README Phone section and CONTRIBUTING.md Phone app: the splash.
- Not checked by hand: launching a browser on the display was denied in this session. To check on a phone: cold start paired (splash until connected), unpaired (straight to install or pairing), desktop offline (splash leaves after the first failed attempt, banner shows).

## Review

| Reported | Fixed |
|---|---|
| Splash sticks forever if `api.connect()` or `isPaired()` hangs (no timeout) | Yes: `setTimeout(hideSplash, 10000)` at boot |
| Refused or unpaired hello flashes the connecting screen before setup | Yes: `await closed(reason)` in `connect()` |
| Splash not inert for screen readers; `role="status"` wraps an `h1` | Partly: `role="status"` moved to `#splash-status`, `h1` is now `strong`. No `inert`: the splash lasts seconds at most and the 10 s backstop ends it |
| Sync vendor scripts in `<head>` block the splash | Yes: `defer` on them (they still run in order, before the `app.js` module) |
| Light `theme_color` turns the status bar light in dark mode | Yes: reverted to `#4a4ed8`; `background_color` already matched |
| CONTRIBUTING.md claims the splash shows before any script | Yes: true now with `defer`; documented, with the 10 s backstop |
| Result said `hideSplash()` runs when `connect()` returns early | Yes: wording fixed (setup or the backstop hides it there) |
