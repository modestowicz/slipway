# Plan: move Slipway data into markdown files

Goal: the data lives in markdown files inside each project's git worktrees. An agent working in a worktree reads and writes them with its own file editing tools. The Slipway server and UI are a view on top of the files, and also create projects and features (folders, git repos, worktrees). SQLite and the agent API go away.

## 1. Folder layout

`REPO_DIR` (env var, required) holds every project and feature worktree side by side:

```
<REPO_DIR>/
├── Example/                          # project = main worktree, branch main
│   └── backlog/
│       ├── meta.md                   # project description
│       └── old-feature/              # merged feature, shown in the Archive tab
│           ├── meta.md
│           └── 10-backend.md
└── Example-new-feature/              # feature = worktree, branch new-feature
    └── backlog/
        └── new-feature/
            ├── meta.md               # feature description and plan
            ├── 10-schema.md
            └── 20-backend.md
```

- Project name = folder name. Feature name = worktree folder name minus `<Project>-`; it is also the branch name.
- A project is a folder under `REPO_DIR` whose `.git` is a directory and which has `backlog/meta.md`. Folders without it are ignored, so only projects created by Slipway show up.
- A feature worktree is a folder whose `.git` is a file. Its `gitdir:` line ends in `.../<Project>/.git/worktrees/<folder>`; match the project by that path's segments, not by resolving it (the paths may come from another machine).
- Names: `^[A-Za-z0-9][A-Za-z0-9._-]*$`, no `..`, not ending in `.lock`, so a name is always a valid folder and branch name.
- The nested `backlog/<feature>/` keeps merges into main conflict-free; main collects merged features over time.

## 2. File format

Project and feature `meta.md`:

```markdown
Layout mode toggle. The plan for the feature goes here.
```

- The whole file is the description; there is no frontmatter and no metadata. A feature description must be non-empty; a project description can be empty.

Phase file `<number>-<slug>.md`:

```markdown
---
status: inprogress
---
# Backend

Schema and handlers
```

- Order = the leading number, compared as a number (gaps of 10 leave room to insert). Ties sort by file name.
- Name = the first `# ` heading. Description = everything after it.
- `status` is the only frontmatter field: `todo`, `inprogress`, `blocked` or `done`. No frontmatter or no `status` means `todo`.
- No ids, timestamps or paths in files. Phase id = file name, feature id = name, project id = name. `updated_at` comes from mtime.

Validation (`web/shared/rules.js` stays the single source):

- Phase: a frontmatter line is not `key: value`, the frontmatter block is not closed, unknown key, unknown `status`, file name not `<number>-<slug>.md`, no `# ` heading, duplicate number.
- Feature `meta.md` missing or with an empty body.
- A project `meta.md` cannot be invalid.

Invalid files are never hidden. They are shown in place, with a small error icon next to the title, and the error is shown on hover:

- An invalid phase goes in the Blocked column on the board, whatever its status. In the archive it stays in its place in the ordered list.
- A phase without a valid number sorts after the numbered ones, by file name. A phase without a `# ` heading uses its file name as its name.
- A feature with an invalid `meta.md` is still listed, with the error icon.

## 3. Who writes what

| Action | Who | How |
|---|---|---|
| Create project | UI | `git init -b main <REPO_DIR>/<Project>`, write `backlog/meta.md`, `git commit --allow-empty -m "Initialize <Project>"` |
| Create feature | UI | `git -C <Project> worktree add -b <feature> <REPO_DIR>/<Project>-<feature> main`, write `backlog/<feature>/meta.md` |
| Edit feature description and plan | agent | edits `meta.md` directly |
| Create, edit, reorder, delete phases | agent | edits files directly |
| Change phase status | agent | `slipway status <file> <status>`, or a valid hand edit |

- The empty initial commit is the only commit Slipway makes. It never commits backlog files; they go in with the code.
- The UI does not change phases or their status, and does not delete projects or features (that would remove repos or worktrees). Removing is done with git outside Slipway.
- Git runs through `node:child_process` `execFile` (no shell), with the name already validated.

## 4. CLI: `bin/slipway.js`

No dependencies; shares the parser and rules with the server.

```sh
slipway check [dir]                  # default ./backlog; prints file:error lines, exit 1 if any
slipway status <file> <status>       # validates, rewrites only the status line, keeps the body
```

Agent guard: `scripts/backlog-hook.js`, a Claude Code `PostToolUse` hook on `Edit|Write`. It reads the hook JSON from stdin and takes `tool_input.file_path`. If the file is under a `backlog/` folder, it runs the same check as `slipway check` on that folder. On errors it prints them to stderr and exits 2, so they go back to the agent; otherwise it exits 0. No dependencies. The README documents the `settings.json` entry for the hook and a CLAUDE.md snippet for projects:

```markdown
## Backlog
- This feature's plan is `backlog/<feature>/meta.md`; its phases are `backlog/<feature>/<number>-<slug>.md`. Edit them directly.
- A phase file starts with an optional `status:` frontmatter, then a `# Name` heading and the description.
- Change status with `slipway status <file> <todo|inprogress|blocked|done>`.
- Set a phase to `done` in the same commit as the code that completes it.
```

## 5. Server

`server/app.js` keeps the HTTP server, static files, the localhost host check, the `SLIPWAY_READY` line and clean shutdown. It drops SQLite and `DB_PATH`. New module `server/store.js`: scan, parse, validate, atomic write (temp file + `rename`).

UI routes (names in paths are URL-encoded):

| Method | Path | Body / result |
|---|---|---|
| GET | `/api/projects` | `[{name, description}]` |
| POST | `/api/projects` | `{name, description?}`; `409` if the folder exists |
| GET | `/api/projects/{p}/features` | open features (worktrees not merged into main) |
| POST | `/api/projects/{p}/features` | `{name, description}`; `409` if the folder or branch exists |
| GET | `/api/projects/{p}/features/{f}` | feature with `phases` in order |
| GET | `/api/projects/{p}/archive` | merged features from main's `backlog/`, phases in order, no statuses |
| GET | `/api/events` | SSE `data: change`, as now |

- A feature whose folder exists in main's `backlog/` counts as merged: it is in the archive, not on the board, even if its worktree still exists.
- A feature or phase that is invalid carries `error` (a string); valid ones have no `error`.
- Watching: `fs.watch(<worktree>/backlog, {recursive: true})` for each project and feature worktree, plus a non-recursive watch on `REPO_DIR` for new folders. Debounce about 150 ms, rescan the affected project, send `change`. Never watch whole worktrees (`node_modules`).
- The server exits with an error if `REPO_DIR` is unset or missing.

## 6. UI

- Header: pick a project, create one (name, description).
- Project screen tabs: **Board** (open features in the sidebar, phases in four columns) and **Archive** (merged features, phases as an ordered list without status).
- Create feature form: name, description. The new worktree path is shown, not editable.
- Cards are read-only; no drag and drop.
- Invalid features and phases show an error icon next to the title, with the error on hover (see section 2).
- URL hash: `#/projects/<name>/features/<name>` and `#/projects/<name>/archive`.

## 7. Export from SQLite

`scripts/export-db.js` (one-off, uses `node:sqlite`) reads `data/slipway.db` and writes `export/`, laid out like `REPO_DIR` (`export/` goes into `.gitignore`):

- `export/<Project>/backlog/meta.md`
- `export/<Project>-<feature>/backlog/<feature>/meta.md`
- phases as `<10 * rank>-<slug>.md`, ranked by `(position, id)`
- Names that are not valid folder names are slugged and reported. Old `path` and `metadata` values are dropped.

You then move the files into the real repo folders. The export creates no git repos.

## 8. Tests

- Each test makes its own temp `REPO_DIR` with real git repos and worktrees (`GIT_AUTHOR_*`/`GIT_COMMITTER_*` env set), never the real repo.
- `tests/store.test.js`: parsing, validation, ordering, atomic write, status rewrite keeps the body.
- `tests/cli.test.js`: `check` exit codes and output, `status`, the hook script (exit 2 with errors for a bad backlog file, exit 0 for a file outside `backlog/`).
- `tests/api.test.js`: rewritten for the new routes, including project and feature creation, merged-feature archive, watcher sending `change` after a file edit.
- `tests/ui/`: board, archive tab, create forms.
- Export script: one test on a small temp DB.

## 9. Milestones

1. `store.js` and new `rules.js`: parse, validate, scan, write; tests.
2. CLI `check` and `status`, hook script; tests. Usable by agents before the UI changes.
3. Server on `store.js`: routes, git operations, archive; SQLite removed; API tests.
4. Watcher and SSE.
5. UI: project tabs, create forms, read-only cards, error icons.
6. Export script.
7. README and CLAUDE.md rewritten (layout, file format, CLI, hook, env vars; the design constraints lose "no git integration"); `PLAN.md` deleted.

## Known limits

- The CLI must be reachable from the agent's environment (`node <path>/bin/slipway.js` or `npm link`). An agent in a container that does not mount Slipway cannot run it; hand edits plus the error icons on the board still work.
- Worktrees outside `REPO_DIR`, or not named `<Project>-<feature>`, are not found.
- `fs.watch` recursive on Linux is implemented in userland in Node 22; fine for small `backlog/` folders.
