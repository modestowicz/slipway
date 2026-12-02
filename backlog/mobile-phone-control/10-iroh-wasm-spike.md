---
status: done
---
# iroh WASM spike

Prove the chosen channel before building on it: iroh 1.x compiled to WASM reaches a native iroh endpoint through n0's public relay. Throwaway code in the scratchpad, nothing committed except this file's result.

- Toolchain in the container: `rustup target add wasm32-unknown-unknown`; `cargo install wasm-bindgen-cli` at the exact `wasm-bindgen` version the spike's `Cargo.lock` resolves.
- A native endpoint (`iroh = "1.5"`, tokio) that binds with the default (n0) relays, prints its endpoint address as a ticket string and echoes every bi stream on ALPN `slipway/1`.
- A `cdylib` crate built for `wasm32-unknown-unknown` with iroh's browser support (check the iroh docs "Wasm browser support" for the features and `getrandom` setup it needs), exposing one `wasm-bindgen` function: dial a ticket, open a bi stream, send bytes, return the echo.
- Run the WASM in Node 22 (`wasm-bindgen --target web`, a small `.mjs` loader; Node has a global `WebSocket`) against the native endpoint, over the internet through the relay.
- Record in `## Result

The channel works: iroh 1.5 built to WASM, run in Node 22, dials a native iroh 1.5 endpoint over n0's public relay and gets the echo back. The spike code is throwaway, kept only in the session scratchpad.

- **Versions**: `iroh 1.5.0`, `iroh-tickets 1.0.0`, `wasm-bindgen 0.2.130` (resolved by `Cargo.lock`; `wasm-bindgen-cli` installed at the same version), `wasm-bindgen-futures 0.4`, `console_error_panic_hook 0.1`, `getrandom 0.3.4` (the tree also has 0.2.17 via `ring` and 0.4.3 via iroh).
- **Native crate**: `iroh = "1.5"` (default features), `iroh-tickets = "1"`, `tokio` with `full` (the spike's choice; the desktop needs at least `rt-multi-thread`, `macros`, `io-util`).
- **WASM crate**: `iroh = { version = "1.5", default-features = false, features = ["tls-ring"] }`; `getrandom = { version = "0.3", features = ["wasm_js"] }`; `crate-type = ["cdylib"]`. Tokio is in the tree through iroh (`rt`, `macros`, `sync`, `time`, `io-util`), but no tokio runtime runs: `wasm-bindgen-futures` drives the futures. No extra features on getrandom 0.2 or 0.4: `ring` enables what it needs for wasm32 itself. Endpoint: `Endpoint::builder(presets::N0).bind()`, the same call as native.
  - A crate shared by both (`slipway-link`) must take iroh with `default-features = false, features = ["tls-ring"]` and let the native binary turn the default features back on in its own dependency.
  - The getrandom cfg goes in `.cargo/config.toml` as `[target.wasm32-unknown-unknown] rustflags = ['--cfg', 'getrandom_backend="wasm_js"']`. Cargo reads it from the directory cargo runs in and its parents, so in the repo it goes in the root `.cargo/config.toml` (it only affects the wasm32 target).
  - Release profile for size: `opt-level = "z"`, `lto = true`, `codegen-units = 1`, `panic = "abort"`. In a workspace profiles come only from the root `Cargo.toml`: put them under `[profile.release.package.<crate>]` there (`opt-level` and `codegen-units` can be set per package; `lto` and `panic` cannot, so leave them out or use a separate `[profile.phone]` with `inherits = "release"`). Do not set `strip`: `wasm-bindgen` then warns that the `target_features` section is missing. Strip in `wasm-opt` instead.
- **Toolchain**: `rustup target add wasm32-unknown-unknown`, `cargo install wasm-bindgen-cli --version 0.2.130 --locked`. `ring` compiles C for wasm32 and needs `clang` (`sudo apt-get install clang`); without it the build fails with `failed to find tool "clang"`.
- **wasm-opt**: Debian's `binaryen` is version 108 and too old: validation fails without feature flags, and its `--all-features` output does not load in Node (`CompileError: invalid value type 0x0`). binaryen 132 (npm `binaryen@132`) works: `wasm-opt --strip-debug --strip-producers --enable-nontrapping-float-to-int --enable-bulk-memory --enable-reference-types --enable-multivalue --enable-sign-ext --enable-mutable-globals -Oz`.
- **Size** of `_bg.wasm`, release profile above without `strip`: after `wasm-bindgen` 3 215 555 bytes, 1 022 127 gzipped (`gzip -9`); after `wasm-opt` 1 930 101, 860 443 gzipped. About 0.86 MB over the wire on first load, then cached by the service worker.
- **Latency**: both ends ran in the container (Europe), both connected through the home relay `euc1-1.relay.n0.iroh.link`, so this is relay-path latency from one network, not a phone on carrier data. Connect 265 ms; small echo, one bi stream per round trip, mostly 63–87 ms, two outliers around 200 ms in 40 rounds. A phone adds its carrier latency to the relay.
- **Finding the desktop**: in the browser, `presets::N0` adds `PkarrPublisher` and `PkarrResolver` against `https://dns.iroh.link/pkarr` (no plain-DNS lookup in browsers). Four tickets dialed from WASM, in one run:
  - the relay URL in the ticket: connect 265 ms;
  - the endpoint ID only: 386 ms, the relay found through the pkarr lookup;
  - a stale relay URL (`use1-1` while the home relay is `euc1-1`; the old relay still up): 1112 ms;
  - an unreachable relay URL (`https://relay.invalid./`): 1119 ms.

  In both stale cases the dial falls back to the lookup and finds the current relay, so a changed home relay slows the connect by about a second and does not break it. The phone can store the desktop's endpoint ID and the last relay URL as a hint. Discovery depends on n0's pkarr server even with an own relay (`relay_url`): removing n0 entirely needs an own pkarr server too, or a stored relay URL that stays valid. Not tested: the desktop offline while the phone dials (expect a timeout error).
- **Hosts the browser contacts**: the relay over `wss://` and `https://` (n0: `*.relay.n0.iroh.link`), and `https://dns.iroh.link` for pkarr. For the CSP: `connect-src wss://*.relay.n0.iroh.link https://*.relay.n0.iroh.link https://dns.iroh.link`, plus the own relay's host when `relay_url` is set (a CSP in the PWA cannot know it in advance: allow `wss:` and `https:`, or list it at deploy time).
- **Ticket**: encode the address with `iroh_tickets::endpoint::EndpointTicket` (`endpoint…` base32 text, parse and display included). Lengths: 63 characters with the ID only, 122 with the relay URL, 151 with the relay URL and two direct IP addresses. The phone cannot use direct IPs, so the pairing ticket keeps only the relay address. Phase 30's `Ticket { addr, secret }` is one text, for example the `EndpointTicket` text, `.` and the secret as 26 base32 characters: about 150 characters. With a `PHONE_URL` of about 50, the QR URL is about 210 characters, well within a QR at medium error correction (not generated in the spike).
- **Direct only, no relay**: yes for `presets::Minimal` (no relay, no address lookup) on both ends, dialing the server's `ep.addr()` (IP addresses only) over the container's network: connects and echoes. Phase 30 tests can use this. Not tried: a `presets::N0` endpoint with only its relay disabled.
- **Native side**: `Endpoint::builder(presets::N0).alpns(vec![b"slipway/1".to_vec()]).bind()`, then `ep.online().await` before reading `ep.addr()`, so the relay URL is in it. `conn.remote_id()` gives the peer's endpoint ID for the paired-device check.

## Review

| Reported | Fixed |
|---|---|
| tokio and shared-crate iroh features not recorded | Yes |
| `.cargo/config.toml` and release profile placement in a workspace | Yes |
| working wasm-opt setup not carried into phases 50 and 70 | Yes: phases 50 and 70 updated |
| latency output not saved; measured from one host, not a phone | Yes: rerun with output saved, scope stated |
| hosts for the CSP `connect-src` not named | Yes |
| three dials claimed, two in the server log | Yes: rerun in one session, four dials, four connections logged (the first log had been restarted) |
| changed-relay conclusion from a case where the old relay was up | Yes: unreachable-relay case tested too, offline desktop noted as untested |
| ticket format unclear against phase 30's `Ticket` and phase 40's `#pair=` | Yes: one text, as phase 30 says |
| direct-only claim broader than the test | Yes: limited to `presets::Minimal` |
| `relay_url` does not remove the n0 dependency (phase 40) | Yes: noted here and in phase 40 |
| spike `Cargo.toml` had `strip = "symbols"`, contradicting the result | Yes: removed, sizes measured again |
| what enables getrandom 0.2's JS support | Yes: `ring`, nothing to set |
| clang missing from phase 70's workflow | Yes |
