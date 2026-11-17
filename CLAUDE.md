# Slipway

See `README.md` for the folder layout, file format and app. Keep the README up to date when behavior changes.

## Running in this container

The agent runs inside a Docker container (see the container instructions for the display, screenshots and `tauri-driver`).

- `cargo test`: `slipway-core` tests. Needs `git`. Build output goes to `$CARGO_TARGET_DIR`.
- `npm run tauri dev`: the Tauri app on display `:99`. The app has no `devUrl`; it loads `web/` directly.
- `npm run test:ui`: builds the debug app with `tauri build --debug --no-bundle` (embeds `web/`), then runs `tests/ui/` over `tauri-driver` on port 4444. Stop any `npm run tauri dev` and `tauri-driver` first, so only one app runs on the display and the port is free.
- `web/vendor/xterm/` and `web/vendor/marked/` hold vendored builds (versions in `VERSIONS`); replace them from npm, do not edit them.
- Run `cargo test` after Rust changes. Run `npm run test:ui` after UI or command changes.

<!-- slipway -->
## Backlog

- This worktree's feature is the folder in `backlog/` named after the current git branch. Its `meta.md` is the feature's description and plan; its other `.md` files are the phases. Edit them directly.
- Phase file name: `<number>-<slug>.md`, for example `10-schema.md`, `20-backend.md`. Numbers set the order and must be unique.
- Phase file content: an optional frontmatter with only a `status:` line (`todo`, `inprogress`, `blocked` or `done`; none means `todo`), then a `# Name` heading, then the description:

  ```markdown
  ---
  status: inprogress
  ---
  # Backend

  Schema and handlers
  ```

- Keep `meta.md` non-empty and keep each phase in this format: the Slipway app shows invalid files with an error.
- Set a phase to `inprogress` when you start it and to `done` in the same commit as the code that completes it.
