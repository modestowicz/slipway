# Slipway

See `README.md` for the API, data model and design constraints. Keep the README up to date when behavior changes.

## Running in this container

The agent runs inside a Docker container. Chrome runs on the host.

- `npm test`: API tests. Each test starts the server on a free port with a temp DB.
- `npm run test:ui`: UI tests through Playwright over CDP. The container environment already sets everything they need:
  - `CHROME_CDP_HOST=host.docker.internal`, `CHROME_CDP_PORT=9222`: Chrome on the host.
  - `DEV_SERVER_URL=http://localhost:5629`: the host's port 5629 maps to the container's port 5173. Chrome opens the app through this URL.
  - `NODE_PATH`: global npm modules, where `playwright-core` is installed. It is not in `package.json`.
- The UI tests bind port 5173 themselves. Stop any running `npm start` before you run them.
- `cargo test`: `slipway-core` and `slipway-cli` tests. Needs `git`. Build output goes to `$CARGO_TARGET_DIR`.
- `npm run tauri dev`: the Tauri app on display `:99` (see the container instructions). There is no `devUrl`, so a plain debug build shows `about:blank`; for `tauri-driver`, build with `npx tauri build --debug --no-bundle`, which embeds `web/`.
- Run `npm test` after every change. Run `cargo test` after Rust changes. Run `npm run test:ui` after UI changes.
