# Slipway

See `README.md` for the folder layout, file format, CLI and app. Keep the README up to date when behavior changes.

## Running in this container

The agent runs inside a Docker container (see the container instructions for the display, screenshots and `tauri-driver`).

- `cargo test`: `slipway-core` and `slipway-cli` tests. Needs `git`. Build output goes to `$CARGO_TARGET_DIR`.
- `npm run tauri dev`: the Tauri app on display `:99`. The app has no `devUrl`; it loads `web/` directly.
- `npm run test:ui`: builds the debug app with `tauri build --debug --no-bundle` (embeds `web/`), then runs `tests/ui/` over `tauri-driver` on port 4444. Stop any `npm run tauri dev` and `tauri-driver` first, so only one app runs on the display and the port is free.
- `web/vendor/xterm/` holds vendored builds (versions in `VERSIONS`); replace them from npm, do not edit them.
- Run `cargo test` after Rust changes. Run `npm run test:ui` after UI or command changes.
