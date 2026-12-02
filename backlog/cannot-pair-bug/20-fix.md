---
status: done
---
# Fix

Use n0's relays without the trailing dot on the desktop and the phone, and stop the service worker from handling cross-origin requests.

## Steps

1. `crates/slipway-link/src/lib.rs`: add one helper that turns a `RelayUrl` with a trailing-dot host into the same URL without the dot, and one that returns n0's default relay map (`iroh::defaults::prod::default_relay_map()`) with dotless URLs. Unit-test it: no URL in the map ends its host with `.`, and a URL without a dot stays as it is.
2. `src-tauri/src/phone.rs` `start`: without `relay_url`, bind with `presets::N0` and `.relay_mode(RelayMode::Custom(<dotless n0 map>))`. The desktop's home relay, the ticket and the address it publishes for lookup then carry dotless URLs. `relay_url` and `SLIPWAY_RELAY=disabled` stay as they are.
3. `phone/wasm/src/lib.rs` `connect`: bind with the same dotless map. Strip the dot from the relay URLs in the address it dials (from a ticket or a stored address), so pairing URLs and pairings from before the fix also work.
4. `phone/sw.js`: return early for requests to another origin, so the relay's `/ping` goes to the network directly.
5. Run `cargo test`, `npm run build:phone`, `npm run test:phone` and `npm run test:ui`. Also run the test server from step 2 on n0's relays by hand, and check that the phone WASM in Node pairs with it through a dotless relay URL.
6. README.md: no change in behavior to document, except removing the cause from any known limit it matches. CONTRIBUTING.md: mention that the relay URLs are dotless, and why.
7. Ask the user to check pairing on the iPhone once the change is merged and deployed to GitHub Pages: the fix cannot be tested in Safari here.

## Result

- `slipway-link`: `dotless(&RelayUrl)`, `n0_relays()` (n0's default map with dotless hosts) and `dotless_addr(EndpointAddr)`, with a unit test.
- Desktop (`src-tauri/src/phone.rs`): without `relay_url`, binds with `presets::N0` and `RelayMode::Custom(n0_relays())`. `relay_url` and `SLIPWAY_RELAY=disabled` unchanged.
- Phone (`phone/wasm/src/lib.rs`): binds with `n0_relays()` and dials `dotless_addr(addr)`; `Session.address` is then dotless too, so a stored dotted address is rewritten on the next connect.
- `phone/sw.js`: requests to another origin are not handled.
- CONTRIBUTING.md: why the relay URLs are dotless. README.md: no known limit matched the cause, unchanged.
- Tests: `cargo test`, `npm run build:phone`, `npm run test:phone` (4 pass) and `npm run test:ui` (53 pass). By hand, the test server bound on n0's relays: with `n0_relays()` the ticket holds `https://euc1-1.relay.n0.iroh.link/`, and the phone WASM in Node pairs, calls and reconnects from its stored address. With iroh's default (dotted) map, as an old desktop, the dotted ticket also pairs and the stored address comes back dotless.
- Not tested: Safari. The user checks pairing on the iPhone after the deploy to GitHub Pages.

## Review

| Reported | Fixed |
|---|---|
| `dotless` panics on a host that is only a dot (`https://./`) from a crafted ticket | Yes: such a URL stays as it is, so the dial fails instead; tested |
| Relays found through address lookup from an older desktop keep the dot; CONTRIBUTING.md overstated the fallback | Yes: CONTRIBUTING.md now says the fallback covers tickets and addresses that carry the relay URL. An updated desktop publishes dotless URLs |
| A configured `relay_url` with a trailing dot is not stripped | Yes: the desktop binds with `dotless(&url)` |
| `n0_relays()` ignores iroh's forced staging relays | No: nothing in Slipway uses the staging switch |
| The test hard-codes 4 relays | Yes: compares with the length of iroh's default map |
