---
status: done
---
# Review and security

Review the branch and check it for code that could harm the host.

## Result

Fix in `phone/app.js` (`offlineState()`, hints list `#offline-hints`) and `phone/style.css` (`.offline [hidden]`): with a protocol version error the offline screen says `Update Slipway on the desktop, or reload the app` and hides the hints and **Retry now**.

- `npm run test:phone`: passed, 4 of 4.
- Phase 20's Chrome checks rerun: the outdated case (mocked `api.js` rejecting with a protocol version error) shows the update heading, the reason, and hides the hints and the button; **Retry now** (mocked) still works; the offline screen with the real WASM and the test server stopped shows `Can't reach the desktop` after 17 s.
- Phase 10's checks are not affected (no Rust change).
- Security: `git diff main...HEAD` adds `n0-future` as a direct dependency of `slipway-link`; it was already in `Cargo.lock` through iroh, so no new package or build script. No install scripts, no new network or file access. No warnings.

## Review

| Reported | Fixed |
|---|---|
| With an older desktop protocol, the offline screen says `Can't reach the desktop` and shows a **Retry now** that does nothing (`connect()` returns on `outdated`). | Yes: update heading, hints and button hidden. |
