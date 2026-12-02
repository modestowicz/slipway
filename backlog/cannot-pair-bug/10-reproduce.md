---
status: done
---
# Find the cause

Find which layer fails when the phone pairs and gets "timed out".

## Result

Found from the user's report, without a reproduction in the container:

- Desktop: macOS. The QR code shows at once, so `endpoint.online()` did not time out, and the ticket holds the relay URL.
- The phone's Safari console:
  - `WebSocket connection to 'wss://euc1-1.relay.n0.iroh.link./relay' failed`: the server did not accept the certificate.
  - `Fetch API cannot load https://euc1-1.relay.n0.iroh.link./ping`, wrapped in `FetchEvent.respondWith received an error` by the service worker.
- iroh 1.5 defines n0's relay hostnames as fully qualified, with a trailing dot (`iroh-1.5.0/src/defaults.rs`: `euc1-1.relay.n0.iroh.link.` and the others). Native TLS on the desktop accepts that name. WebKit compares the dotted name with the certificate and rejects it, so the phone's endpoint never reaches the desktop's relay, nor its own home relay, and the QUIC connect times out.
- The existing Node test passes because it uses a local relay at an IP address.
