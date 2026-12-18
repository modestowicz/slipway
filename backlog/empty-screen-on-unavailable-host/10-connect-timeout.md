---
status: done
---
# Connect timeout

Make the phone's connect fail in bounded time when the desktop is not reachable.

- `crates/slipway-link/Cargo.toml`: add `n0-future` as a dependency, at the version already in `Cargo.lock` (0.3), so no new package comes in.
- `crates/slipway-link/src/client.rs`: `CONNECT_TIMEOUT` (15 s). Wrap the dial (`endpoint.connect`) and the hello in `Client::connect` in one `n0_future::time::timeout`; on timeout return `Err("desktop not reachable")`. Document it on the function.
- `phone/wasm/src/lib.rs`: nothing new should be needed: the `Err` branch already closes the endpoint. Check it, and update the `on_close` / `connect` doc comments if they list reasons.
- `phone/api.js`: add `desktop not reachable` to the reasons listed on `connect` / `onClose` comments if they list them.
- Test in `crates/slipway-link/tests/link.rs`: connecting to an endpoint that does not answer (for example the address of an endpoint that was bound then closed, or one bound without the ALPN and never accepting, whichever really stalls) fails with `desktop not reachable` within `CONNECT_TIMEOUT` plus a margin. If the address fails fast instead of stalling, use a target that stalls, so the test covers the timeout.
- `CONTRIBUTING.md`: in the phone WASM JS API, note that `connect` rejects with `desktop not reachable` after 15 s.
- `cargo fmt --all`.

## Done when

- `cargo test` passes, with the new timeout test.
- `cargo build -p slipway-phone --target wasm32-unknown-unknown` builds (install the target with `rustup target add wasm32-unknown-unknown` if missing), so the timeout compiles for WASM.
- `npm run build:phone` then `npm run test:phone` pass (install `wasm-bindgen-cli` 0.2.130 and run `npm install` for binaryen if missing).

## Result

Hand-off: `crates/slipway-link/src/client.rs` has `pub const CONNECT_TIMEOUT` (15 s, re-exported from the crate). `Client::connect` wraps the dial and the hello in `n0_future::time::timeout` and fails with `desktop not reachable`. `n0-future` 0.3 is a direct dependency of `slipway-link`; it was already in `Cargo.lock`, so no new package. `phone/wasm/src/lib.rs` is unchanged: its `Err` branch already closes the endpoint. The phone app gets the reason through `api.connect()` rejecting, so phase 20 sees `desktop not reachable` in `closed(reason)`. Doc comment in `phone/api.js` and the JS API in `CONTRIBUTING.md` are updated.

- `cargo test`: passed, with the new `gives_up_on_a_desktop_that_does_not_answer` test. The test dials a UDP socket that never replies and fails after 15.0 s, so the dial really stalls without the timeout.
- `cargo build -p slipway-phone --target wasm32-unknown-unknown`: passed (built with the `phone` profile via `npm run build:phone`; it needed `clang`, installed in the container).
- `npm run build:phone` then `npm run test:phone`: passed, 4 of 4, the WASM test included.
