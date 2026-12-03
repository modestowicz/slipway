---
status: done
---
# Backend: keep awake

Config field, managed state and two commands in `src-tauri`.

- `src-tauri/Cargo.toml`: `keepawake = "0.6"` (default features only; `bin` pulls in a CLI).
- `src-tauri/src/main.rs`:
  - `Config`: `#[serde(default, skip_serializing_if = "std::ops::Not::not")] keep_awake: bool`, doc comment: keeps the system from idle sleep while the app runs.
  - Managed state `struct Awake(Mutex<Option<keepawake::KeepAwake>>)` (default `None`). Dropping the `KeepAwake` releases it.
  - `fn awake_on(app) -> Result<(), String>`: unless already held, `keepawake::Builder::default().idle(true).reason("Slipway keeps agents running").app_name("Slipway").app_reverse_domain("com.modestowicz.slipway").create()`, error mapped to `keeping the system awake failed: <error>`; store it.
  - Commands, both **sync** (no `async`): Tauri runs sync commands on the main thread, and on Windows `SetThreadExecutionState` belongs to the thread that set it, so the assertion is made and dropped on one thread that lives as long as the app. Say this in a one-line comment.
    - `get_keep_awake() -> bool`: whether the assertion is held (not the config value, so a refused start shows off).
    - `set_keep_awake(app, enabled: bool) -> Result<(), String>`: on: `awake_on`, then `update_config(keep_awake = true)`; on failure return the error and change nothing. Off: drop the assertion, then `update_config(keep_awake = false)`.
  - `setup`: if `read_config` has `keep_awake`, `awake_on`; print an error with `eprintln!("keep awake: {e}")` (the UI shows the switch off).
  - Register both commands.
- Check that `KeepAwake` is `Send` (it goes in a `Mutex` in managed state); if not on some platform, keep it in a `thread_local!` on the main thread instead.
- Run `cargo check -p slipway-app` and `cargo test`.

## Result

- `keepawake = "0.6"` in `src-tauri/Cargo.toml` (default features).
- `src-tauri/src/main.rs`: `Config.keep_awake`, managed `Awake`, `awake_on`, sync commands `get_keep_awake` / `set_keep_awake`, applied in `setup` with an `eprintln!` on failure.
- `set_keep_awake(true)` also releases the assertion it just made when the config cannot be saved, so the held state always matches the switch.
- `KeepAwake` is `Send` on all three platforms: plain assertion ids / execution state on macOS and Windows, zbus connections on Linux. The Linux build checks it at compile time through the managed `Mutex`.
- The 5-hour window usage could not be tracked: `statusline-input.json` has only `seven_day`.
- `cargo check -p slipway-app` and `cargo test` pass.

## Review

| Reported | Fixed |
|---|---|
| `set_keep_awake(false)` released the assertion before saving, so a failed save turned it back on at the next start | Yes: the setting is saved first, then released |
| On Linux, GNOME and KDE automatic suspend may ignore logind's `idle` lock | No: cannot be checked in this container; added to the README known limits planned in phase 20, for a check on a real desktop |
| The logind call on the main thread can freeze the window while D-Bus is slow | No: the main thread is needed for Windows; added to the README known limits in phase 20 |
| Windows release depends on the commands staying sync; nothing enforces it | No: the comment says so; confirm with `powercfg /requests` on Windows |
| README and CONTRIBUTING do not list the commands yet | No: planned in phase 20 |
