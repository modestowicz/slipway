---
status: done
---
# Phone WASM client

The iroh client for the PWA: a `wasm-bindgen` wrapper over the `slipway-link` client, built into `phone/pkg/`.

- `crates/slipway-phone/`: `cdylib`, depends on `slipway-link` and `wasm-bindgen`, `wasm-bindgen-futures`, `js-sys`, with the iroh browser setup the spike recorded. Not a default workspace member (only builds for `wasm32-unknown-unknown`): add it to `members`, keep `default-members = ["crates/*"]` working by excluding it there, or move it out of `crates/` to `phone/wasm/` if that is simpler.
- JS API (all async, errors reject with a string):
  - `generateKey() -> Uint8Array` (32 bytes) and `connect(key, addrOrTicket, name?) -> Session`: with a ticket, sends its secret in the hello (pairing) and resolves with the desktop address to store; with a stored address, a plain hello.
  - `session.call(cmd, args) -> value`.
  - `session.onEvent(callback)`: `{event, payload}`.
  - `session.terminal(project, feature, cols, rows, onData) -> Terminal`, `terminal.write(Uint8Array)`, `terminal.resize(cols, rows)`, `terminal.close()`, `terminal.exited -> Promise<code>`.
  - `session.onClose(callback)`: the connection ended (desktop offline, unpaired, relay lost).
- Build: `npm run build:phone` = `cargo build -p slipway-phone --release --target wasm32-unknown-unknown && wasm-bindgen --target web --out-dir phone/pkg <wasm>`, plus `wasm-opt` from npm `binaryen@132` (a dev dependency; Debian's binaryen 108 breaks the module) with the flags the spike recorded. `phone/pkg/` is in `.gitignore`: the deploy builds it (phase 70).
- Check in Node 22 like the spike: a small `node --test` file `tests/phone/link.test.js` that starts a native test server (an example binary in `slipway-link`, `cargo run -p slipway-link --example test-server`, printing its address with the relay disabled), connects with the built WASM, pairs, calls, opens a terminal echo. Skipped when `phone/pkg/` is not built. If a relay-less WASM connection is impossible (browser builds are relay only), run a local relay with iroh's `test-utils` in the example instead; record which.
- README: `crates/slipway-phone/` (or `phone/wasm/`) and `phone/pkg/` in the layout, `npm run build:phone` and its toolchain (`rustup target add wasm32-unknown-unknown`, `clang`, `cargo install wasm-bindgen-cli --version <pinned>`).
- Run `cargo test`, `npm run build:phone` and the Node test.

## Result

- `phone/wasm/` (crate `slipway-phone`), not `crates/`: a workspace member, outside `default-members = ["crates/*"]`, so `cargo test` does not build it. `wasm-bindgen` pinned to `=0.2.130`, the installed CLI's version. Size settings in a root `[profile.phone]` (`inherits = "release"`, `opt-level = "z"`, `lto`, `codegen-units = 1`), since `lto` cannot be set per package. No `panic = "abort"`: wasm32-unknown-unknown aborts already.
- JS API as planned, plus `session.close()` (closes the connection and the endpoint; the test needs it to end cleanly). `exited` resolves with `null` when the terminal stream ends without an exit (detached or disconnected). `call` args and results cross as JSON (`JSON.stringify`/`parse`), no extra crate. `onEvent` resolves once subscribed. The stored address is the desktop's `EndpointTicket` text (`session.address`); `connect` tells a pairing ticket from it by trying `Ticket` first.
- The phone endpoint binds with `presets::N0`, as the spike did: the n0 relays as home relay and pkarr lookup. A desktop with an own `relay_url` is still reached, because the ticket carries its relay URL.
- `npm run build:phone`: `cargo build --profile phone`, `wasm-bindgen --target web --out-dir phone/pkg`, then `wasm-opt` from npm `binaryen@132` (new dev dependency, `^132.0.0`) with the spike's flags. `_bg.wasm` is 1 988 093 bytes. `/phone/pkg/` is in `.gitignore`.
- Relay-less WASM is impossible (no UDP in browsers), so the test server (`crates/slipway-link/examples/test-server.rs`) runs a local relay: `iroh-relay` with the `server` feature as a dev dependency, plain HTTP on localhost (the relay client maps `http` to `ws`), so Node needs no TLS trust. Not iroh's `test-utils`: its relay is HTTPS with a self-signed certificate. The desktop endpoint binds `presets::Minimal` with only that relay, and prints a ticket with the relay address only, as the desktop does. The fake handler echoes `echo` calls and broadcasts them as `change`, echoes terminal input and resizes, and exits with code 3 on Ctrl+D.
- `npm run test:phone` (`tests/phone/link.test.js`, skipped without `phone/pkg/`): refused wrong secret, pairing, reconnect with the stored address, close reason, `call` and a refused call, an event, a terminal (attach size, echo, resize, exit code), detach (`null`). Passes in about 6 s once the example is built. The phone endpoint still tries n0's relays and pkarr, so the test contacts the internet, but its connection goes through the local relay.
- `cargo test` passes. Clippy is not installed in the container: not run.

## Review

| Reported | Fixed |
|---|---|
| `call` args that `JSON.stringify` turns into `undefined` (a function) throw instead of rejecting | Yes: rejects with "args are not JSON", tested |
| README toolchain is Debian only; Apple clang has no wasm32 target | Yes: macOS note (`brew install llvm`, `CC_`/`AR_wasm32_unknown_unknown`) |
| Test teardown kills the server before closing the session | Yes: the session closes at the end of the test body |
| A test server that prints nothing fails later with an unrelated error | Yes: asserts the ticket |
| The test contacts n0's relays and pkarr; not checked offline | No: noted in the Result; the connection itself goes through the local relay |
| A reconnect without `close()` leaves a second endpoint with the same key; `free()` does not close | Yes: README says to call `close()` first |
| A truncated pairing ticket rejects with "invalid address" | Yes: input with a `.` returns the ticket error, tested |
| `onEvent` also delivers `{event: "lagged"}`, and each call subscribes again | Yes: in the README |
| The endpoint stays open when the connection ends on its own; a reconnect after `onClose` competes with it | Yes: `connect` closes the endpoint once the connection closes |
| The phone uses n0's relays and pkarr also when the desktop has its own `relay_url` | No: the planned trade-off; pkarr finds the desktop after a relay change (spike), a relay-only map would not |
| The `iroh-relay` server dev dependency is built by every `cargo test` | No: built once and cached; a separate crate costs more structure than the build |
| `ctrl_c()` never fires, the test sends SIGTERM | Yes: `pending()`, tokio `signal` feature removed |
| `panic = "abort"` has no effect on wasm32 | Yes: removed |
| The test server's sink `Arc` is never shared | Yes: a plain `Mutex` |
