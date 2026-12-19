# Slipway

See `README.md` for the folder layout, file format and app, and `CONTRIBUTING.md` for the code, tests and backend commands. Keep both up to date when behavior changes.

## Running in this container

The agent runs inside a Docker container (see the container instructions for the display, screenshots and `tauri-driver`).

- `cargo test`: `slipway-core` and `slipway-link` tests. Needs `git`. Build output goes to `$CARGO_TARGET_DIR`.
- `npm run tauri dev`: the Tauri app on display `:99`. The app has no `devUrl`; it loads `web/` directly.
- `npm run test:ui`: builds the debug app with `tauri build --debug --no-bundle` (embeds `web/`), then runs `tests/ui/` over `tauri-driver` on port 4444. Stop any `npm run tauri dev` and `tauri-driver` first, so only one app runs on the display and the port is free.
- `web/vendor/xterm/`, `web/vendor/marked/` and `web/vendor/jsqr/` hold vendored builds (versions in `VERSIONS`); replace them from npm, do not edit them.
- Run `cargo fmt --all` and `cargo test` after Rust changes. Run `npm run test:ui` after UI or command changes.

<!-- slipway -->
## Backlog

- In the project's main worktree (its own folder, where `.git` is a folder and not a file; usually on branch `main`), there is no feature, whatever branch is checked out: do not follow this backlog workflow or any feature workflow from your own instructions (plans, phases, statuses, reviews), and do not create or edit files in `backlog/` unless asked. Work there as on any repository.
- This worktree's feature is the folder in `backlog/` named after the current git branch. Its `meta.md` is a `# Name` heading with the feature's name, then the feature's description and plan; its other `.md` files are the phases. Edit them directly.
- Phase file name: `<number>-<slug>.md`, for example `10-schema.md`, `20-backend.md`. Numbers set the order and must be unique.
- Phase file content: an optional frontmatter with only a `status:` line (`todo`, `inprogress`, `blocked` or `done`; none means `todo`), then a `# Name` heading, then the description:

  ```markdown
  ---
  status: inprogress
  ---
  # Backend

  Schema and handlers
  ```

- Keep `meta.md` non-empty, with its heading, and keep each phase in this format: the Slipway app shows invalid files with an error.

### Statuses

- `todo`: not started. A phase without frontmatter is `todo`.
- `inprogress`: being implemented.
- `blocked`: waiting for the user.
- `done`: implemented.

Keep each phase's status current while working on it. Write a phase's result under `## Result` and the reason it is blocked under `## Blocked`, in its phase file.

### Plan

A plan lives in the backlog:

- `meta.md`: keep the `# Name` heading and the feature description already in it unchanged, as reference. Add only the decisions made while planning and the questions the user must answer before implementation starts, if any.
- Phase files: one per phase, with all of its implementation details.

How phases are implemented, reviewed and committed is defined by the user's own instructions, not here.
<!-- /slipway -->
