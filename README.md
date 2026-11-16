# Slipway

A local kanban board for tracking implementation phases of features developed in git worktrees.
It has a web UI for a human and a JSON API for an LLM agent.

Hierarchy: **project** (main git worktree) → **feature** (working worktree) → **phase** (implementation step).
Phase status is one of `todo`, `inprogress`, `blocked`, `done`.

Paths are stored as text only. Slipway never reads, validates or executes them, and has no git integration.

## Run

Requires Node.js `>=22.13`. The server has no dependencies, so `npm start` needs no `npm install`.

```sh
npm start   # serves the UI at http://localhost:5173/ and the API at /api
npm test
npm run test:ui   # drives Chrome over CDP; needs CHROME_CDP_HOST, DEV_SERVER_URL (mapped to port 5173), playwright-core on NODE_PATH, and the dev server stopped
```

When the server is ready, it prints one line to stdout: `SLIPWAY_READY http://<host>:<port>`.
If the port is taken, it exits with a non-zero code and an error on stderr.
On `SIGTERM` or `SIGINT` it stops accepting connections, closes the DB and exits.

`node:sqlite` is still experimental in Node 22. The start script hides its `ExperimentalWarning`.

## Environment variables

| Variable  | Default            | Meaning |
|-----------|--------------------|---------|
| `HOST`    | `0.0.0.0`          | Bind address. |
| `PORT`    | `5173`             | Port. `0` binds a free port; the ready line prints the real one. |
| `DB_PATH` | `data/slipway.db`  | SQLite file. The directory is created on start. |
| `WEB_DIR` | `web/`             | Static UI files. |

Default paths resolve from the script location, not from the current working directory.

The server answers only requests addressed to `localhost`, `127.0.0.1` or `[::1]`; any other host name gets `403`. This blocks DNS rebinding.
There is no authentication. In a container, publish the port only to localhost (`-p 127.0.0.1:5173:5173`).
Keep `data/` on a volume, or the DB is lost when the container is rebuilt.

## Web UI

Open `http://localhost:5173/`.

- **Header**: pick a project, create or edit one.
- **Sidebar**: features of the selected project, with name and path.
- **Board**: phases of the selected feature in three columns: To do, In progress, Done. Cards sort by `position`.
  - Drag a card to another column to change its status. If the request fails, the card goes back and an error appears.
  - Click a card to edit it. The form also has a status selector, so drag and drop is optional.
- **Forms**: every field is editable. `metadata` is edited as raw JSON. Delete asks for confirmation and says what the cascade removes.
- A new feature's path is filled from the project path and the feature name until you type your own.

The selection lives in the URL hash (`#/projects/1/features/3`), so reload and links work.
The board refetches as soon as anyone writes through the API, so agent changes show up at once. One tab per browser holds the `/api/events` stream and relays it to the other tabs, so open tabs do not use up Chrome's 6 connections per host. The board also refetches every 5 seconds, on window focus and on reconnect, to catch changes it missed. While a form is open, a card is being dragged or the tab is hidden, it waits and refetches once that ends.

## Data model

SQLite file with three tables, created on start (`CREATE TABLE IF NOT EXISTS`, no migrations). The schema lives in `server/app.js`.

- `projects`: `name` (unique), `path` (main worktree), `metadata`.
- `features`: `project_id`, `name` (unique per project), `description`, `path` (working worktree), `metadata`.
- `phases`: `feature_id`, `name`, `description`, `position`, `status`.

All rows have `id`, `created_at` and `updated_at`. `metadata` is a free-form JSON object for anything beyond `path`.
`position` is the phase order inside a feature, independent of status. Positions are never renumbered, so gaps and ties are allowed; ties sort by `id`.

## API for agents

Base URL: `http://localhost:5173/api`. Bodies are JSON. `POST` and `PATCH` must send `Content-Type: application/json`, or they get `415`. Errors are `{"error": "<message>"}`.

| Method | Path | Body |
|--------|------|------|
| GET    | `/projects` | |
| POST   | `/projects` | `{name, path, metadata?}` |
| GET, PATCH, DELETE | `/projects/{pid}` | PATCH: any of `{name, path, metadata}` |
| GET    | `/projects/{pid}/features` | |
| POST   | `/projects/{pid}/features` | `{name, path, description, metadata?}` |
| GET, PATCH, DELETE | `/projects/{pid}/features/{fid}` | PATCH: any of `{name, description, path, metadata}` |
| GET    | `/projects/{pid}/features/{fid}/phases` | |
| POST   | `/projects/{pid}/features/{fid}/phases` | `{name, description?, position?, status?}` |
| GET, PATCH, DELETE | `/projects/{pid}/features/{fid}/phases/{phid}` | PATCH: any of `{name, description, position, status}` |
| GET    | `/events` | Server-sent events stream for the UI. Sends `data: change` after every successful `POST`, `PATCH` or `DELETE`. |

Rules:

- `GET /projects/{pid}/features/{fid}` returns the feature **with its phases**. Use it to read your current work.
- Every project and feature has a `path`. Match it to your working directory to find your ids.
- `POST` returns `201`, `DELETE` returns `204`, others return `200`.
- `PATCH` changes only the fields you send and sets `updated_at`.
- Validation (`400`): `name` and `path` are non-empty strings; feature `description` is non-empty, phase `description` is any string; `metadata` is a JSON object; `status` is `todo`, `inprogress`, `blocked` or `done`; `position` is an integer.
- Values are stored as sent, not trimmed: `"foo"` and `"foo "` are different names.
- Unknown fields return `400`, so typos fail loudly.
- `404`: unknown id, or a child that is not under the given parent.
- `409`: duplicate project name, or duplicate feature name inside a project.
- A phase created without `position` gets the feature's highest position + 1.
- Deleting a project or a feature also deletes everything under it.
- An unknown `/api` path, or a known path with the wrong method, returns `404`.
- Concurrent writes from the UI and an agent: the last write wins.

### Examples

Find your project and feature:

```sh
curl -s localhost:5173/api/projects
curl -s localhost:5173/api/projects/1/features
```

Read a feature and its phases:

```sh
curl -s localhost:5173/api/projects/1/features/3
```

Add a phase:

```sh
curl -s -X POST localhost:5173/api/projects/1/features/3/phases \
  -H 'Content-Type: application/json' \
  -d '{"name": "Backend", "description": "Schema and handlers"}'
```

Start and finish a phase:

```sh
curl -s -X PATCH localhost:5173/api/projects/1/features/3/phases/7 \
  -H 'Content-Type: application/json' -d '{"status": "inprogress"}'
curl -s -X PATCH localhost:5173/api/projects/1/features/3/phases/7 \
  -H 'Content-Type: application/json' -d '{"status": "done"}'
```

Delete a phase:

```sh
curl -s -X DELETE localhost:5173/api/projects/1/features/3/phases/7
```

Create a project and a feature:

```sh
curl -s -X POST localhost:5173/api/projects \
  -H 'Content-Type: application/json' \
  -d '{"name": "editor", "path": "/repo/editor"}'
curl -s -X POST localhost:5173/api/projects/1/features \
  -H 'Content-Type: application/json' \
  -d '{"name": "layout-mode", "path": "/repo/worktrees/layout-mode", "description": "Layout mode toggle", "metadata": {"branch": "feat/layout-mode"}}'
```

## CLI for agents on markdown backlogs

`slipway` is the command line side of the coming markdown backlog (`PLAN.md`): it checks backlog files in a feature worktree and sets phase status. It works on files only and does not need the Node app.

Install (needs a Rust toolchain; it has no GUI dependencies, so it builds headless in agent containers):

```sh
cargo install --path crates/slipway-cli
```

```sh
slipway check [dir]              # default ./backlog; prints file: error lines, exit 1 if any
slipway status <file> <status>   # todo, inprogress, blocked or done; rewrites only the status line
slipway hook                     # Claude Code PostToolUse hook, see below
```

- `check` treats each subfolder of `dir` as a feature: `meta.md` must exist and be non-empty, and each other `.md` file must be a valid phase (`<number>-<slug>.md`, optional `status:` frontmatter, a `# ` heading, no duplicate numbers).
- `status` keeps the body and the file's line endings. It adds the frontmatter if there is none, and fixes an unknown status. It refuses, and leaves the file as it is, if the result would still be an invalid phase. It writes atomically (temp file, then rename).
- `hook` reads the hook JSON on stdin and takes `tool_input.file_path`. If the file is under a `backlog/` folder at a worktree root (next to `.git`), it checks that folder. On errors it prints them to stderr and exits 2, so Claude Code sends them back to the agent. Otherwise it exits 0. Unreadable input exits 1.

Hook entry for `settings.json`:

```json
{ "hooks": { "PostToolUse": [{ "matcher": "Edit|Write", "hooks": [{ "type": "command", "command": "slipway hook" }] }] } }
```

Snippet for a project's CLAUDE.md:

```markdown
## Backlog
- This feature's plan is `backlog/<feature>/meta.md`; its phases are `backlog/<feature>/<number>-<slug>.md`. Edit them directly.
- A phase file starts with an optional `status:` frontmatter, then a `# Name` heading and the description.
- Change status with `slipway status <file> <todo|inprogress|blocked|done>`.
- Set a phase to `done` in the same commit as the code that completes it.
```

## Desktop app (in progress)

`src-tauri/` is the coming Tauri v2 app (`PLAN.md`). It has no working UI yet: the window shows the old web UI, which still talks to `/api` and fails. `npm start` is still the app.

```sh
npm install        # once: @tauri-apps/cli
npm run tauri dev  # opens the window; needs the Tauri system dependencies (WebKitGTK on Linux)
```

The repos folder is stored in `<app_config_dir>/config.json` as `{"repo_dir": "..."}` (on Linux `~/.config/com.modestowicz.slipway/`). The file is read on every command, so a hand edit applies at once.

Commands, callable from the devtools console with `window.__TAURI__.core.invoke(name, args)`. Errors reject with a string.

| Command | Args | Result |
|---|---|---|
| `get_repo_dir` | | path or `null` |
| `set_repo_dir` | `path` | saves it; error if it is not an absolute path to a folder. A broken config file is replaced |
| `list_projects` | | `[{name, description}]` |
| `list_features` | `project` | open features `[{name, description, path, error?}]` |
| `get_feature` | `project, feature` | open feature with `phases: [{file, name, description, status, updated_at, error?}]` in order |
| `get_archive` | `project` | merged features with `phases` in order, without `status` |

The dialog plugin is loaded (`window.__TAURI__.dialog.open`) for the coming folder picker.

## Project layout

```
server/app.js         # HTTP server, routing, SQLite access, static files, ready line
web/index.html        # single page
web/app.js            # UI state, board, drag and drop, forms
web/api.js            # the only module that calls fetch; builds relative /api URLs
web/shared/rules.js   # statuses and field validation, shared by server and UI
web/style.css
tests/api.test.js     # API tests: server on a free port with a temp DB
tests/ui/             # UI tests over CDP
Cargo.toml            # Rust workspace for the coming Tauri app (see PLAN.md)
crates/slipway-core/  # markdown backlogs: names, phase parsing, validation, scan, check, atomic write, status rewrite
crates/slipway-cli/   # `slipway` binary: check, status, hook
src-tauri/            # Tauri v2 app: config file and read commands over slipway-core
```

The crates are the start of the move to a Tauri app on markdown files (`PLAN.md`). The Node app does not use them. `cargo test` runs their tests (`src-tauri` has none and is not a default workspace member); the core tests make a temp repos folder with real git repos and worktrees, the CLI tests run the built `slipway` binary on temp folders.

The server uses built-in modules only (`node:http`, `node:sqlite`, `node:fs`, `node:path`). The UI is vanilla JS with no build step.
`web/shared/rules.js` is the single source of validation. The UI runs it for early feedback; the server runs it on every write.

## Design constraints

Slipway is kept portable to a future Tauri desktop app, where `server/app.js` runs as a Node single-executable sidecar and the window loads the page from it. Keep these rules so the port adds a shell without changing the server or the UI:

1. All logic stays in the server. One HTTP API serves both the UI and the agent; no Tauri IPC.
2. The UI uses only standard web APIs and `web/api.js`. A desktop-only feature becomes a server endpoint.
3. Every path comes from configuration or `import.meta.dirname`, never from `process.cwd()`.
4. No runtime dependencies and no native addons. Import built-in modules with the `node:` prefix.
5. Keep the `SLIPWAY_READY` line and clean shutdown on signals; the desktop shell depends on them.
