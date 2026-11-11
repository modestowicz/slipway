# Slipway

A local kanban board for tracking implementation phases of features developed in git worktrees.
It has a web UI for a human and a JSON API for an LLM agent.

Hierarchy: **project** (main git worktree) → **feature** (working worktree) → **phase** (implementation step).
Phase status is one of `todo`, `inprogress`, `done`.

Design notes: [docs/skeleton-plan.md](docs/skeleton-plan.md).

## Run

Requires Node.js `>=22.13`. There are no dependencies, so no `npm install` is needed.

```sh
npm start   # serves the UI at http://localhost:5173/ and the API at /api
npm test
npm run test:ui   # drives Chrome over CDP; needs CHROME_CDP_HOST, DEV_SERVER_URL (mapped to port 5173), playwright-core on NODE_PATH, and the dev server stopped
```

When the server is ready, it prints one line to stdout: `SLIPWAY_READY http://<host>:<port>`.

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

Rules:

- `GET /projects/{pid}/features/{fid}` returns the feature **with its phases**. Use it to read your current work.
- Every project and feature has a `path`. Match it to your working directory to find your ids.
- `POST` returns `201`, `DELETE` returns `204`, others return `200`.
- `PATCH` changes only the fields you send.
- Unknown fields return `400`, so typos fail loudly.
- `404`: unknown id, or a child that is not under the given parent.
- `409`: duplicate project name, or duplicate feature name inside a project.
- A phase created without `position` gets the feature's highest position + 1.
- Deleting a project or a feature also deletes everything under it.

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
