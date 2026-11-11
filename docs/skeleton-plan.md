# Slipway: skeleton plan

A local kanban board for tracking implementation phases of features developed in git worktrees.
It has a web UI for a human and a JSON API for an LLM agent.

## Goals

- Start with one command inside the container. No install step, no build step.
- Use a three-level hierarchy: **project** (main git worktree), **feature** (working worktree), **phase** (implementation step).
- Show a feature board with phases in three columns: `todo`, `inprogress`, `done`. Drag a card to change its status.
- Let the user edit all data and metadata of projects, features and phases in the UI.
- Expose an API so an agent can read a feature of a given project and CRUD its phases.
- Keep the shape portable to a Tauri desktop app without a rewrite. See [Desktop portability](#desktop-portability-tauri).

## Non-goals (v1)

- No authentication or multi-user support. The app is for local use only.
- No git integration. Paths are stored as text and are never read, validated on disk or executed.
- No drag-to-reorder inside a column. Phase order is edited in the phase form.
- No history, undo or soft delete.

## Stack

| Concern  | Choice | Why |
|----------|--------|-----|
| Runtime  | Node.js `>=22.13`, built-in modules only (`node:http`, `node:sqlite`, `node:fs`, `node:path`) | Node 22.23 is in the container. Zero runtime dependencies means `npm install` is not needed to run. Same language as the UI and the Tauri tooling. |
| Modules  | ES modules (`"type": "module"` in `package.json`) | The server and the browser can import the same shared module. |
| Storage  | SQLite file through `node:sqlite` (`DatabaseSync`), default `data/slipway.db` | One file, transactional, foreign keys with cascade delete. No native addon to compile. |
| Frontend | One static page: `web/index.html`, `web/app.js`, `web/api.js`, `web/style.css` | Vanilla JS, native HTML5 drag and drop, native `<dialog>` for forms. No build step. |
| Shared   | `web/shared/rules.js` | Status values and field validation, used by the server and by the UI forms. One source of truth. |
| Tests    | Built-in `node:test` runner and `node:assert` | Same zero-dependency rule. |

Run command:

```sh
npm start        # same as: node --disable-warning=ExperimentalWarning server/app.js
npm test         # node --test tests/*.test.js
```

`node:sqlite` is still marked experimental in Node 22 and prints an `ExperimentalWarning`. The start script hides that warning. `package.json` sets `"engines": {"node": ">=22.13"}`, because 22.13 is the first 22.x release that has `node:sqlite` without a flag.

Configuration through environment variables:

- `HOST`, default `0.0.0.0` so the container port can be published to the host.
- `PORT`, default `5173`. `PORT=0` binds a free port, and the ready line prints the real one.
- `DB_PATH`, default `data/slipway.db`. The directory is created on start. Mount `data/` as a volume to keep data across container rebuilds.
- `WEB_DIR`, default `web/` next to the `server/` directory. It is resolved from the script location, never from the current working directory.

The server never relies on the current working directory. Every path comes from configuration or from the script location, so the same code runs in the container and as a packaged sidecar.

## Data model

```sql
PRAGMA foreign_keys = ON;

CREATE TABLE IF NOT EXISTS projects (
  id          INTEGER PRIMARY KEY,
  name        TEXT NOT NULL UNIQUE,
  path        TEXT NOT NULL,              -- main git worktree
  metadata    TEXT NOT NULL DEFAULT '{}', -- free-form JSON object
  created_at  TEXT NOT NULL DEFAULT (datetime('now')),
  updated_at  TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE TABLE IF NOT EXISTS features (
  id          INTEGER PRIMARY KEY,
  project_id  INTEGER NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
  name        TEXT NOT NULL,
  description TEXT NOT NULL DEFAULT '',
  path        TEXT NOT NULL,              -- working git worktree
  metadata    TEXT NOT NULL DEFAULT '{}',
  created_at  TEXT NOT NULL DEFAULT (datetime('now')),
  updated_at  TEXT NOT NULL DEFAULT (datetime('now')),
  UNIQUE (project_id, name)
);

CREATE TABLE IF NOT EXISTS phases (
  id          INTEGER PRIMARY KEY,
  feature_id  INTEGER NOT NULL REFERENCES features(id) ON DELETE CASCADE,
  name        TEXT NOT NULL,
  description TEXT NOT NULL DEFAULT '',
  position    INTEGER NOT NULL,           -- order within the feature
  status      TEXT NOT NULL DEFAULT 'todo'
              CHECK (status IN ('todo', 'inprogress', 'done')),
  created_at  TEXT NOT NULL DEFAULT (datetime('now')),
  updated_at  TEXT NOT NULL DEFAULT (datetime('now'))
);
```

Rules:

- `path` is a first-class column because the UI and the agent need it directly. Any other metadata goes into `metadata`, a JSON object edited as raw JSON.
- `position` is the phase order inside the feature, independent of status. Each column sorts cards by `(position, id)`.
- When a phase is created without `position`, it gets `max(position) + 1` within the feature.
- Positions are not renumbered when a phase is moved or deleted. Gaps and ties are allowed.
- The schema is created with `CREATE TABLE IF NOT EXISTS` on start. No migration tool in v1.

## HTTP API

One JSON API serves both the UI and the agent. Resources are nested, so every request is scoped to a project. A feature that does not belong to the given project returns `404`, and so does a phase that does not belong to the given feature.

Base path: `/api`. Request and response bodies are JSON (`Content-Type: application/json`).

### Projects

| Method | Path | Body | Result |
|--------|------|------|--------|
| GET    | `/api/projects` | | List of projects |
| POST   | `/api/projects` | `{name, path, metadata?}` | `201` + project |
| GET    | `/api/projects/{pid}` | | Project |
| PATCH  | `/api/projects/{pid}` | any of `{name, path, metadata}` | Updated project |
| DELETE | `/api/projects/{pid}` | | `204`. Cascades to its features and phases. |

### Features

| Method | Path | Body | Result |
|--------|------|------|--------|
| GET    | `/api/projects/{pid}/features` | | List of features (without phases) |
| POST   | `/api/projects/{pid}/features` | `{name, path, description, metadata?}` | `201` + feature |
| GET    | `/api/projects/{pid}/features/{fid}` | | Feature **with its phases** (agent read endpoint) |
| PATCH  | `/api/projects/{pid}/features/{fid}` | any of `{name, description, path, metadata}` | Updated feature |
| DELETE | `/api/projects/{pid}/features/{fid}` | | `204`. Cascades to its phases. |

### Phases

| Method | Path | Body | Result |
|--------|------|------|--------|
| GET    | `/api/projects/{pid}/features/{fid}/phases` | | Phases sorted by `position` |
| POST   | `/api/projects/{pid}/features/{fid}/phases` | `{name, description?, position?, status?}` | `201` + phase |
| GET    | `/api/projects/{pid}/features/{fid}/phases/{phid}` | | Phase |
| PATCH  | `/api/projects/{pid}/features/{fid}/phases/{phid}` | any of `{name, description, position, status}` | Updated phase |
| DELETE | `/api/projects/{pid}/features/{fid}/phases/{phid}` | | `204` |

### Agent read example

`GET /api/projects/1/features/3`

```json
{
  "id": 3,
  "project_id": 1,
  "name": "layout-mode",
  "description": "Add layout mode to the editor",
  "path": "/repo/worktrees/layout-mode",
  "metadata": {"branch": "feat/layout-mode"},
  "created_at": "2026-11-11 09:00:00",
  "updated_at": "2026-11-11 09:00:00",
  "phases": [
    {"id": 7, "feature_id": 3, "name": "Backend", "description": "...", "position": 1, "status": "done"},
    {"id": 8, "feature_id": 3, "name": "UI", "description": "...", "position": 2, "status": "inprogress"}
  ]
}
```

The agent finds ids with `GET /api/projects` and `GET /api/projects/{pid}/features`. Each response includes `path`, so the agent can match its current working directory to a feature.

### Validation and errors

The server is the trust boundary, so it validates every write. The rules live in `web/shared/rules.js`. The UI forms run the same rules for early feedback, but the server never trusts the UI's check:

- `name` and `path` are non-empty strings after trimming.
- `description` is a string; for features it is required and non-empty after trimming.
- `metadata` is a JSON object, not an array or scalar.
- `status` is one of `todo`, `inprogress`, `done`.
- `position` is an integer.
- Unknown fields are rejected so agent typos fail loudly.

Errors use one shape: `{"error": "<message>"}`.

| Code | When |
|------|------|
| `400` | Invalid JSON, invalid field, unknown field |
| `404` | Unknown id, or child not under the given parent |
| `403` | `Host` header is not `localhost`, `127.0.0.1` or `[::1]`. This blocks DNS rebinding. |
| `409` | Duplicate project name, or duplicate feature name inside a project |
| `415` | `POST` or `PATCH` without `Content-Type: application/json`. This blocks cross-site simple requests (CSRF). |
| `500` | Unexpected error, logged to stderr |

`PATCH` updates only the fields sent and sets `updated_at`.

Values are stored as sent. `name` and `path` are not trimmed, so `"foo"` and `"foo "` are different names. An unknown `/api` path, or a known path with the wrong method, returns `404`. There is no request body size limit, because the app is for local use only.

## Web UI

One page served at `/`. Static files are served from `WEB_DIR`. The UI calls only the API above, and only through `web/api.js`. That module is the single place that builds request URLs. They are relative (`/api/...`), so the page works from any origin that also serves the API.

Layout:

- **Header**: project dropdown with "New project" and "Edit project" buttons.
- **Sidebar**: features of the selected project, with "New feature". Each item shows name and path. The selected feature has "Edit feature".
- **Main area**: the board of the selected feature. It has three columns: To do, In progress, Done. Each column has a card count. Each card shows position, name and the first line of the description.
  - Drag a card to another column. The UI sends `PATCH {status}` at once and moves the card. If the request fails, the card goes back and an error message appears.
  - Click a card to open the phase form.
  - "New phase" button on the To do column.
- **Forms**: native `<dialog>` for project, feature and phase. All fields are editable. `metadata` is a JSON textarea, checked with `JSON.parse` before submit. Each form has a Delete button that asks for confirmation and says what the cascade deletes.

Behavior:

- The selection is kept in the URL hash (`#/projects/1/features/3`), so reload and links work.
- The board refetches every 5 seconds and on window focus, so agent changes appear. Refetch is skipped while a dialog is open or a drag is active.
- An empty state with a create button is shown when there are no projects, no features or no phases.
- Accessibility: cards are focusable. Each card has a status `<select>` in its form, so status can change without drag and drop.

## Desktop portability (Tauri)

The desktop app is a future option, not v1 work. v1 follows these rules so that the port adds a shell without changing the server or the UI.

### Target desktop shape

```
Tauri app (Rust shell, no business logic)
 ├─ spawns sidecar: slipway-server  (server/app.js packaged as a Node single executable application)
 │    env: HOST=127.0.0.1, PORT=8765, DB_PATH=<appDataDir>/slipway.db, WEB_DIR=<bundled web/>
 ├─ waits for the ready line on stdout, then opens its window at http://127.0.0.1:8765/
 └─ kills the sidecar on app exit
Agent ── HTTP ──> http://127.0.0.1:8765/api   (same API as the web version)
```

Why a sidecar HTTP server instead of Tauri commands (IPC): the agent runs outside the app and needs HTTP. One HTTP API for both the UI and the agent keeps a single backend. Tauri IPC would be a second API to keep in sync.

Why the window loads the page from the sidecar instead of from bundled assets: the page and the API share one origin. That means no CORS, no API base URL switch and no frontend change. The UI needs no Tauri APIs, so the remote page needs no IPC permissions.

### Rules for v1

1. **All logic stays in the server.** The Tauri shell only starts, stops and shows the server. No Rust business logic.
2. **No Tauri-only frontend features.** The UI uses only standard web APIs and `web/api.js`. A desktop-only feature, such as "open worktree in editor", is added later as a server endpoint, not as IPC.
3. **All paths come from configuration.** `DB_PATH` and `WEB_DIR` are set by Tauri to the app data directory and the bundled resources. The defaults resolve from `import.meta.dirname`, never from `process.cwd()`. The web files are Tauri resources, not assets inside the executable, so the server reads them from `WEB_DIR` the same way in both modes.
4. **Ready signal.** After the socket is bound (the `listening` event), the server prints one line to stdout: `SLIPWAY_READY http://<host>:<port>`. Tauri waits for this line before it opens the window. If the port is taken (`EADDRINUSE`), the server exits with a non-zero code and an error message on stderr. Tauri shows that message.
5. **Clean shutdown.** On `SIGTERM` and `SIGINT` the server stops accepting connections, closes the DB and exits. Windows has no `SIGTERM`, so the process is killed there. SQLite transactions make a hard kill safe.
6. **Fixed, configurable port.** The desktop default is `8765`, so the agent can find the API at a known address. A random port would need a discovery file. That is a later option.
7. **No runtime dependencies and no native addons on the server.** Only built-in modules, so the single executable needs nothing beside it.
8. **Built-in modules only through the `node:` prefix.** A single executable can load built-in modules only, so every other import must be bundled into one file at build time.

### Port steps (later)

1. Add `desktop/` with a Tauri project: `src-tauri/` plus a small loading page shown until the ready line arrives.
2. Build the sidecar per target platform as a Node single executable application (SEA):
   1. Bundle `server/app.js` and `web/shared/rules.js` into one CommonJS file with `esbuild`. It is a build-time dev dependency in `desktop/` only.
   2. Generate the SEA blob with `node --experimental-sea-config sea-config.json`.
   3. Copy the target platform's `node` binary and inject the blob with `npx postject`. On macOS, remove the signature before injection and sign the binary again after it.
   4. Name the result with the target triple, as Tauri's `externalBin` requires.

   The blob can go into a `node` binary downloaded for another platform, so one machine can build all targets. macOS signing still needs a macOS machine. Bun is not used: its compiler does not provide `node:sqlite`.
3. In Rust, spawn the sidecar with `tauri-plugin-shell`, read stdout for `SLIPWAY_READY`, navigate the window, and kill the child in `RunEvent::Exit`.
4. Add `tauri-plugin-single-instance`, so a second launch focuses the window instead of starting a second server on the same port.

## File layout

```
package.json          # "type": "module", engines, start/test scripts, no dependencies
.gitignore            # data/
server/app.js         # HTTP server, routing, SQLite access, static files, ready line
web/index.html
web/app.js            # UI state, board, drag and drop, forms
web/api.js            # the only module that calls fetch
web/shared/rules.js   # statuses and field validation, imported by server and UI
web/style.css
tests/api.test.js     # starts the server on a free port with a temp DB and calls the API
docs/skeleton-plan.md
README.md             # run command, env vars, API summary for agents
desktop/              # later: Tauri shell, not part of v1
```

`server/app.js` uses `node:http` and one `DatabaseSync` connection opened at start with `PRAGMA foreign_keys = ON`. `node:sqlite` is synchronous and Node is single-threaded, so requests never write at the same time. Routing is a short list of `[method, regex, handler]` entries. The static file handler resolves each path inside `WEB_DIR` and rejects anything outside it, such as `../`.

## Implementation phases

1. **Backend core** (done): `package.json`, schema, project, feature and phase handlers, shared validation in `web/shared/rules.js`, errors, static file serving, path configuration, ready line, signal handling.
   - `rules.js` exports `STATUSES`, `FIELDS` (one check per field and kind) and `validate(kind, body, partial)`, which returns an error message or `null`. `partial` skips the required-field check for `PATCH`.
   - A duplicate name is detected from the SQLite error code `2067` (`SQLITE_CONSTRAINT_UNIQUE`) and returns `409`.
   - The status code comes from the method: `POST` returns `201`, `DELETE` returns `204`, others return `200`.
   - Static files support `GET` and `HEAD`. A path ending in `/` serves `index.html`. `GET /` returns `404` until phase 3 adds `web/index.html`.
   - Checked by hand with `curl` against a temporary DB. Automated tests come in phase 2.
2. **API tests** (done): CRUD for each resource, cascade delete, scoping (`404` for a feature from another project), validation (`400`, `409`), default `position`, ready line printed after bind.
3. **Web UI** (done): selectors, board, drag and drop, forms, hash routing, polling.
4. **Docs** (done): README with the run command, env vars and an agent-oriented API summary with `curl` examples.

## Risks and open questions

- **No auth.** By default the server binds to `0.0.0.0` inside the container. Anyone who can reach the published port can change or delete data. Publish the port only to `127.0.0.1` on the host (`-p 127.0.0.1:5173:5173`).
- **Data loss on rebuild.** The DB is lost with the container unless `data/` is on a volume.
- **Desktop API exposure.** In desktop mode the server binds to `127.0.0.1` only. Any local process can still call the API without auth, the same as the web version.
- **`node:sqlite` is experimental in Node 22.** Its API can change in later Node releases. The DB code stays in `server/app.js` behind a few small functions, so a change touches one place.
- **Sidecar size.** A Node single executable contains the full Node runtime and is about 100 MB.
- **SEA build steps are fiddly.** They involve bundling, blob injection and macOS re-signing. These steps exist only in the later desktop build, not in v1.
- **Concurrent edits.** A user and an agent can write at the same time. The last write wins. This is acceptable for v1.
- **Open question:** should the agent API also accept a lookup by worktree path, for example `GET /api/features?path=...`? That would let an agent find its feature without knowing ids. It is not in v1.
