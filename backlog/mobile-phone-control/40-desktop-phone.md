---
status: done
---
# Desktop phone access

Run the iroh endpoint in the desktop app, pair and unpair phones, and serve the allowlisted commands, events and terminals to them.

- `src-tauri/Cargo.toml`: `slipway-link`, `iroh`, `tokio` (as the spike recorded), `qrcode = "0.15"` (SVG renderer, no image features), `getrandom` for the pairing secret.
- `src-tauri/src/phone.rs`:
  - Secret key in `<app_config_dir>/phone.key` (32 bytes; created with mode `0600` on Unix). A broken file is an error shown in the Phone dialog, not replaced silently, since replacing it unpairs every phone.
  - Config (`Config` in `main.rs`): `devices: Vec<Device>` (`{id, name, paired_at}`, `id` the endpoint ID string, `paired_at` in seconds since the epoch), skipped when empty; `relay_url: Option<String>`, an own `iroh-relay` instead of n0's (address lookup still goes through n0's pkarr server, see the spike).
  - The endpoint starts on app start when `devices` is not empty, and on the first `phone_pair`. It runs on `tauri::async_runtime` until the app quits. A failed bind is shown in the Phone dialog and retried on the next `phone_pair`.
  - `Handler` impl:
    - `authorize`: peer in `devices`, or the open pairing's secret matches: then add the device (name trimmed, max 50 characters, `Phone` if empty), clear the pairing, emit `phone_paired` `{id, name}` to the webview.
    - `call` allowlist: `list_projects`, `list_features`, `get_feature`, `get_archive`, `create_feature`. Each calls the existing command function with args deserialized from the JSON; anything else is `"not allowed from a phone: <cmd>"`.
    - `subscribe`: a `tokio::sync::broadcast` channel in app state. The watcher's `change` emit and the `terminal_exit` emit go through one helper that emits to the webview and broadcasts to phones.
    - `terminal`: `terminal::attach` with a new viewer id and the phone's output sink; the handle's `write`, `resize` and drop map to `terminal::write`, `resize` and `detach`.
- Commands:
  - `phone_pair`: starts the endpoint if needed, makes a new pairing (replacing an open one), returns `{url, svg}`: `url` is `<PHONE_URL>#pair=<ticket>`, `svg` the QR code of `url` as an SVG string.
  - `list_devices`: `[{id, name, paired_at}]`.
  - `unpair_device(id)`: removes it from the config and closes its connections (`disconnect`).
- `PHONE_URL`: a constant in `phone.rs`, the placeholder `https://example.invalid/slipway/phone/` until phase 70 sets the real address.
- UI (`web/index.html`, `web/app.js`, `web/api.js`, `web/style.css`):
  - Header button **Phone** after **Instructions**, opening a dialog like **Instructions**.
  - The dialog calls `phone_pair` on open and shows the QR (the backend's SVG, from `qrcode`, set as `innerHTML`), the URL as selectable text, "Scan with the phone camera, install the app, then scan again from the app", and the remaining validity (the QR is replaced when it expires while the dialog is open).
  - Below: **Paired phones**, name and pairing date, each with **Unpair** (confirmation). The list refreshes on `phone_paired`.
  - Errors (bind failure, broken key file) show in the dialog.
- Tests (`tests/ui/app.test.js`):
  - **Phone** opens the dialog with an SVG and a URL starting with `PHONE_URL` and containing `#pair=`; a second open shows a different URL;
  - devices written to the config list in the dialog; **Unpair** removes one from the config.
  - The pairing over iroh itself is covered by the `slipway-link` tests; these tests start the endpoint with the relay disabled if the spike showed binding the n0 relay needs network the test should not depend on (an env var `SLIPWAY_RELAY=disabled` read only in debug builds).
- README: Phone section (pairing, paired phones, what the phone can do, relay and `relay_url`, `phone.key`, security notes), config fields, the three commands, the `phone_paired` event, Known limits (the phone goes through a relay; iOS suspends the app in the background).
- Run `cargo test` and `npm run test:ui`.

## Result

`src-tauri/src/phone.rs` runs the iroh endpoint and implements the `Handler`; the **Phone** dialog pairs and unpairs. `cargo test` passes; `npm run test:ui` passes, 48 tests with the two new ones. The dialog was checked on the display (QR code, URL, validity countdown, paired phone row).

- **Dependencies** (`src-tauri/Cargo.toml`): `slipway-link`, `iroh = "1.5"` (default features back on), `tokio` (`sync`, `time`; the runtime is Tauri's), `qrcode 0.15` with only `svg`, `getrandom 0.3`.
- **State**: `Phone` holds the events broadcast channel (256 events), the running `(Endpoint, Server)` behind a tokio mutex (held while binding, so two calls do not bind twice) and the open `Pairing`. `phone::emit` sends `change` and `terminal_exit` to the webview and to phones.
- **Endpoint**: `presets::N0`, or `RelayMode::custom` with `relay_url`; `presets::Minimal` with `SLIPWAY_RELAY=disabled` in debug builds (the UI tests set it). Started in `setup` when devices are paired, else on `phone_pair`. `phone_pair` waits up to 10 s for `online()`, so the ticket carries the relay URL; without it the ticket has the endpoint ID only and the phone looks the relay up. Direct IPs are stripped from the ticket.
- **Key**: `phone.key` created with `create_new` and mode `0600`; a file that is not 32 bytes is an error telling the user that deleting it unpairs every phone.
- **Handler**: `authorize` accepts a stored device, else checks the pairing secret, stores the device (name trimmed, 50 characters, `Phone` if empty), clears the pairing and emits `phone_paired`. `call` takes string args by key from the JSON object. `terminal` uses viewer ids from 1 up; the handle detaches on drop.
- **Deviations**: `phone_pair` returns `ttl` (seconds) too, for the countdown. **Unpair** confirms inline in the row (`Unpair <name>?` with **Unpair** and **Cancel**), since the dialog already shows the Phone form. The **Phone** button hides without a repos folder, like **Instructions**.
- **Not tested here**: a real phone pairing over the relay (phase 50 and 60 bring the client); pairing over iroh is covered by the `slipway-link` tests.

## Review

| Reported | Fixed |
|---|---|
| `phone.key` created empty, then written: a failed write leaves a broken key | Yes: written to `phone.key.tmp` (mode `0600`), synced, then renamed |
| anyone who sees the QR code within 10 minutes can pair | No: the plan's design (`PAIRING_TTL` from phase 30); the README security notes say so |
| `authorize` returns config errors with local paths to an unpaired peer | Yes: logged, the peer gets a generic message |
| the used QR code stays up after a phone pairs | Yes: `phone_paired` replaces it with a new pairing |
| a failed `phone_pair` leaves the old QR code and a frozen countdown | Yes: QR, URL and countdown cleared, the error shows, no retry until the next open |
| a lagged events receiver can miss `terminal_exit` during the exit wait | No: rare with 256 events, the phone sees the stream end |
| a paired phone can type into feature terminals | No: intended (plan), stated in the README security notes |
| (found while fixing) the Unpair test's wait passed during the confirmation | Yes: waits on the row count |
