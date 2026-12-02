---
status: done
---
# Link protocol

A new crate `crates/slipway-link` with the phone protocol over iroh: framing, ticket, server and client. No Tauri: the desktop plugs in a handler (phase 40), the WASM client reuses the client half (phase 50). Use the versions and ticket format the spike recorded.

- `Cargo.toml`: `iroh`, `tokio` (only the features both native and WASM support for the shared code; the server half behind `cfg(not(target_family = "wasm"))` if it needs more), `serde`, `serde_json`. Workspace member (`crates/*`), so `cargo test` runs its tests.
- Constants: `ALPN = b"slipway/1"`, `VERSION: u32 = 1`, `PAIRING_TTL = 10 min`.
- Frames: `u32` big-endian length, then one kind byte, then the payload. Kinds: `Json` (UTF-8 JSON), `Data` (raw bytes). Max frame 1 MiB; a larger length closes the stream with an error. Helpers `write_json`, `write_data`, `read_frame`.
- Ticket: `Ticket { addr: EndpointAddr, secret: [u8; 16] }`, `to_string` / `FromStr` as the URL-safe text after `#pair=`. Test: round trip, and garbage is an error.
- Streams, each opened by the client, first frame a JSON request:
  - `{"kind":"hello","version":1,"secret":"<hex>"?,"name":"<device name>"?}` must be the first stream of a connection. Reply `{"ok":true}` or `{"error":"..."}`, then the server closes the connection on an error. Other streams before a successful hello are refused.
  - `{"kind":"call","cmd":"...","args":{...}}`: reply `{"ok":<value>}` or `{"error":"..."}`.
  - `{"kind":"events"}`: the server writes `{"event":"change","payload":{...}}` and `{"event":"terminal_exit","payload":{...}}` frames until the connection closes.
  - `{"kind":"terminal","project":"...","feature":"...","cols":80,"rows":24}`: the server replies `{"ok":<process id>}` or `{"error":"..."}`, then `Data` frames with output, and a final `{"exit":<code>}`. The client sends `Data` frames (input) and `{"resize":[cols,rows]}`. Either side finishing the stream detaches.
- Server: `serve(endpoint, handler: Arc<dyn Handler>)` accepts connections, one task per connection and per stream. `trait Handler`:
  - `fn authorize(&self, peer: EndpointId, secret: Option<&str>, name: Option<&str>) -> Result<(), String>`: paired peer, or a valid pairing secret (the handler stores the new device);
  - `fn call(&self, peer, cmd, args) -> Result<Value, String>`;
  - `fn subscribe(&self) -> broadcast::Receiver<Value>` for events;
  - `fn terminal(&self, peer, project, feature, cols, rows, output: Box<dyn Fn(Vec<u8>) -> bool + Send>) -> Result<TerminalHandle, String>` where `TerminalHandle` has `write`, `resize` and detaches on drop. The exit note comes through `output` as today; the server sends the `{"exit"}` frame when the handler's `terminal_exit` event for that process id arrives.
- The server keeps a map of live connections by peer; `disconnect(peer)` closes them (for **Unpair**).
- Client: `Client::connect(endpoint, addr, secret, name) -> Result<Client>` (does the hello), `call(cmd, args) -> Result<Value>`, `events() -> stream of Value`, `terminal(project, feature, cols, rows) -> (Sender for input/resize, stream of output, exit)`. Compiles for native and `wasm32-unknown-unknown`.
- Pairing secret helpers for the handler: `Pairing { secret, expires }`, `check(&self, candidate) -> bool` comparing in constant time (a fold of XORs, no early return) and refusing after `expires`.
- Tests (`crates/slipway-link/tests/link.rs`, tokio, two endpoints in one process on direct addresses with the relay disabled, a fake handler):
  - hello with the right secret pairs; a wrong or expired secret, a reused secret, or an unknown peer without a secret is refused and the connection closed;
  - a stream before hello is refused; a version mismatch returns the version error;
  - call returns the handler's value and error;
  - events deliver what the handler broadcasts;
  - terminal: output reaches the client, input and resize reach the handle, finishing the stream drops the handle, the exit frame arrives;
  - `disconnect(peer)` closes the client's connection;
  - an oversized frame length is an error.
- README: `crates/slipway-link/` in the project layout.
- Run `cargo test`.

## Result

`crates/slipway-link` is in place: `lib.rs` (constants, frames, `Ticket`, the request and reply types), `client.rs` (native and WASM) and `server.rs` (native only). `cargo test` passes, 4 unit tests and 13 in `tests/link.rs`, stable over 5 runs. `cargo check -p slipway-link --target wasm32-unknown-unknown` builds without warnings.

- **Dependencies**: `iroh 1.5` with `default-features = false, features = ["tls-ring"]`, `iroh-tickets 1`, `data-encoding 2` (base32 and hex, already in iroh's tree), `serde`, `serde_json`, `tokio` (`sync`, `io-util`; plus `rt`, `time`, `macros` on native for the server). On wasm32, `getrandom 0.3` with `wasm_js`, and the root `.cargo/config.toml` sets the `getrandom_backend="wasm_js"` cfg for wasm32 only. Phase 50 does not need to add either again.
- **Frames**: the `u32` big-endian length is the payload length, without the kind byte. Kinds: `0` JSON, `1` data. `write_data` splits data larger than `MAX_FRAME` (1 MiB) into several frames. `read_frame` returns `None` at a clean end of stream. The helpers take any tokio `AsyncRead`/`AsyncWrite`, so the unit tests run them on byte slices.
- **Ticket**: `<EndpointTicket text>.<secret as 26 lowercase base32 characters>`. The ticket keeps whatever address it is given, so phase 40 must strip the direct IPs and keep only the relay address. In hello the secret goes as 32 hex characters.
- **Deviations from the plan**:
  - `events` replies `{"ok":null}` once the server has subscribed, before the first event. Without it, the client could not tell when events start to arrive.
  - `Handler::terminal` returns `(process id, Box<dyn TerminalHandle>)`. `TerminalHandle` is a trait with `write` and `resize` returning `Result<(), String>`, and dropping it detaches. The output sink type is `terminal::Sender` from the desktop.
  - The server closes a refused connection with the error message as the QUIC close reason. The client reports that reason when a read fails, so a refusal reaches the phone even if the reply frame is lost. `Client::closed()` returns the reason too: `unpaired` after `disconnect`.
  - The client API: `Client::connect(&endpoint, addr, Option<[u8; 16]>, Option<&str>)`, `call`, `events() -> Events` (`next()`), `terminal() -> (id, TerminalInput, TerminalOutput)`. `TerminalInput` has `write`, `resize` and `finish`. `TerminalOutput::next()` returns `Output::Data` or `Output::Exit(code)`, then `None`. `close()`. There are no `Stream` types, so no futures dependency.
  - `Pairing::new(secret)` takes the secret from the caller. The desktop generates it with `getrandom` in phase 40.
- **Server**: the hello must come within 10 s. `authorize` runs on a blocking thread while the live-connection map is locked, and the connection is added to the map under the same lock. So an **Unpair** that removes the device before calling `disconnect` either refuses the peer or finds and closes its connection. `call` and `terminal` run on blocking threads. Reading terminal input runs in its own task that owns the handle, because a frame read is not safe to cancel inside `select!`. When a `terminal_exit` event arrives for the attached process, the output still queued (the exit note) is sent before `{"exit":code}`. The events stream ends when the phone stops reading, even while no events come (`send.stopped()`).
- After the review: the events stream sends `{"event":"lagged"}` when the server dropped events, and the phone fetches its view again. `serve` needs tokio's multi-thread runtime, because terminal input and resize run in `block_in_place`. Tauri's runtime is multi-thread, and the tests use it too. `serve` ignores connections with another ALPN. An invalid control frame on the terminal stream is ignored. When the output sink closes, the stream waits up to 2 s for the exit event before it ends.
- **Known limit**: terminal output to a phone is queued in an unbounded channel. A phone that reads slower than the output grows the queue; this is marked with `shortcut:` in `server.rs`.

## Review

| Reported | Fixed |
|---|---|
| exit frame lost when the sink closes before the exit event | Yes: waits up to 2 s for the event, with a test |
| a lagged broadcast can swallow `terminal_exit` | No: rare; phase 40 sizes the broadcast channel, and the phone sees the stream end |
| lagged events dropped silently | Yes: `{"event":"lagged"}` frame |
| hello timeout cancels a running `authorize`, stale `conns` entry | Yes: timeout only around reading the request, cleanup after a failed hello too |
| `authorize` under the `conns` lock: deadlock if it calls `disconnect`, poisoning | Partly: documented that it must not call `disconnect`; a panicking handler is a bug, poisoning not handled |
| `TerminalHandle` write and resize block a tokio worker | Yes: `block_in_place` |
| an invalid control frame detaches the terminal | Yes: ignored |
| `serve` does not check the ALPN | Yes |
| the `finish` guard after a stream does nothing (drop finishes) | Yes: removed |
| `write_frame` copies every payload | Yes: header and payload written separately |
| test gaps | Partly: sink closing before exit, refusal after unpair; no tests for the 10 s hello timeout, map cleanup (internal) or the server ending an unread events stream |
