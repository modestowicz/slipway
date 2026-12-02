# Cannot pair bug

When I try to pair from the PWA app, I always got „timed out”. Tried through local network and carrier data as well.

## Decisions

- Cause, from the iPhone's Safari console: `WebSocket connection to 'wss://euc1-1.relay.n0.iroh.link./relay' failed`, the server's certificate was not accepted. iroh 1.5's n0 relay URLs end with a dot (`iroh/src/defaults.rs`). Native TLS accepts the dotted name; WebKit does not, so the phone never reaches the relay and the connection times out. All iPhone browsers use WebKit.
- Fix on both sides with one helper in `slipway-link`: n0's relays without the trailing dot. The desktop binds with them, so its tickets and its published address carry dotless URLs. The phone binds with them and strips the dot from any address it dials, so tickets and stored addresses from before the fix work too.
- The service worker stops handling cross-origin requests: it wrapped the relay's `/ping` failures in `FetchEvent.respondWith` errors.
- Safari cannot run in the container: the user checks pairing on the iPhone after the fix is deployed.
