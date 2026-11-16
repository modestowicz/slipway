# Plan: Slipway as a Tauri app on markdown files

Goal: Slipway becomes a cross-platform desktop app (macOS, Windows, Linux) built with Tauri v2. The data lives in markdown files inside each project's git worktrees. An agent working in a worktree reads and writes them with its own file editing tools. The app is a view on top of the files, and also creates projects and features (folders, git repos, worktrees). The Node server, SQLite, the HTTP API and the agent API go away.

## 1. Folder layout

The **repos folder** holds every project and feature worktree side by side. The user picks it in the app (section 6).

```
<repos folder>/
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
- A project is a folder in the repos folder whose `.git` is a directory and which has `backlog/meta.md`. Folders without it are ignored, so only projects created by Slipway show up.
- A feature worktree is a folder whose `.git` is a file. Its `gitdir:` line ends in `.../<Project>/.git/worktrees/<folder>`; match the project by that path's segments, split on `/` and `\`, not by resolving it (the paths may come from another machine).
- Names: `^[A-Za-z0-9][A-Za-z0-9._-]*$`, no `..`, not ending in `.lock` or `.`, and not a Windows reserved name (`CON`, `PRN`, `AUX`, `NUL`, `COM1`-`COM9`, `LPT1`-`LPT9`, in any case and with any extension). A name is then always a valid folder and branch name on every platform.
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
- Files are UTF-8. Both `\n` and `\r\n` line endings are accepted; a rewrite keeps the file's line endings.

Validation (in `slipway-core`, the single source for the app and the CLI):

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
| Create project | app | `git init -b main <repos>/<Project>`, write `backlog/meta.md`, `git commit --allow-empty -m "Initialize <Project>"` |
| Create feature | app | `git -C <repos>/<Project> worktree add -b <feature> <repos>/<Project>-<feature> main`, write `backlog/<feature>/meta.md` |
| Edit feature description and plan | agent | edits `meta.md` directly |
| Create, edit, reorder, delete phases | agent | edits files directly |
| Change phase status | agent | `slipway status <file> <status>`, or a valid hand edit |

- The empty initial commit is the only commit Slipway makes. It never commits backlog files; they go in with the code.
- The app does not change phases or their status, and does not delete projects or features (that would remove repos or worktrees). Removing is done with git outside Slipway.
- Git runs as the `git` binary through `std::process::Command` (no shell), with the name already validated, so the user's git config applies. On Windows it runs with `CREATE_NO_WINDOW`, so no console window flashes.
- Finding `git`: an app started from Finder, the Dock or the Start menu does not get the shell's `PATH`. Look in `PATH`, then `/opt/homebrew/bin`, `/usr/local/bin` and `/usr/bin` (macOS and Linux). If `git` is not found, or a git command fails (for example no `user.name`), the create form shows git's stderr.

## 4. Code layout

```
Cargo.toml                 # workspace: crates/*, src-tauri
crates/slipway-core/       # names, parse, validate, scan, atomic write, status rewrite, git, watcher; no Tauri
crates/slipway-cli/        # `slipway` binary
src-tauri/                 # Tauri v2 app: commands, events, config, dialog plugin
web/                       # vanilla JS UI, no build step
scripts/export-db.js       # one-off Node export from SQLite
```

- `slipway-core` depends only on `serde` and `notify` (with `notify-debouncer-mini`); `tempfile` as a dev-dependency.
- `src-tauri` adds `portable-pty` for the terminal (section 7). It stays out of `slipway-core`, so the CLI does not pull it in.
- xterm.js and its fit addon are vendored in `web/vendor/xterm/` (UMD build and CSS, pinned version), so the UI keeps no build step.
- The CLI depends only on `slipway-core` and `serde_json` (hook input), so it builds without the GUI libraries (WebKitGTK) and runs headless in agent containers.
- Atomic write: temp file in the same folder, then `std::fs::rename` (replaces the target on every platform).

## 5. CLI: `slipway`

Installed with `cargo install --path crates/slipway-cli`.

```sh
slipway check [dir]                  # default ./backlog; prints file:error lines, exit 1 if any
slipway status <file> <status>       # validates, rewrites only the status line, keeps the body
slipway hook                         # Claude Code PostToolUse hook, see below
```

Agent guard: `slipway hook` is a Claude Code `PostToolUse` hook on `Edit|Write`. It reads the hook JSON from stdin and takes `tool_input.file_path`. If the file is under a `backlog/` folder, it runs `check` on that folder. On errors it prints them to stderr and exits 2, so they go back to the agent; otherwise it exits 0. The README documents the `settings.json` entry:

```json
{ "hooks": { "PostToolUse": [{ "matcher": "Edit|Write", "hooks": [{ "type": "command", "command": "slipway hook" }] }] } }
```

and a CLAUDE.md snippet for projects:

```markdown
## Backlog
- This feature's plan is `backlog/<feature>/meta.md`; its phases are `backlog/<feature>/<number>-<slug>.md`. Edit them directly.
- A phase file starts with an optional `status:` frontmatter, then a `# Name` heading and the description.
- Change status with `slipway status <file> <todo|inprogress|blocked|done>`.
- Set a phase to `done` in the same commit as the code that completes it.
```

## 6. App

`src-tauri` is a thin layer over `slipway-core`. Commands return `Result<T, String>`; the error string is shown in the UI.

| Command | Args | Result |
|---|---|---|
| `get_repo_dir` | | path or `null` |
| `set_repo_dir` | `path` | saves it, restarts the watchers |
| `list_projects` | | `[{name, description, terminal_command?}]` |
| `set_terminal_command` | `project, command` | saves it in the config; empty removes it |
| `terminal_open` | `project, feature, cols, rows, on_data` | starts the process if none runs for this feature, then streams its output to the `on_data` channel |
| `terminal_write` | `project, feature, data` | sends input to the process |
| `terminal_resize` | `project, feature, cols, rows` | resizes the PTY |
| `create_project` | `name, description` | error if the folder exists |
| `list_features` | `project` | open features `[{name, description, path, error?}]` |
| `create_feature` | `project, name, description` | error if the folder or branch exists |
| `get_feature` | `project, feature` | feature with `phases: [{file, name, description, status, updated_at, error?}]` in order |
| `get_archive` | `project` | merged features with `phases` in order, no statuses |

- Event `change` with payload `{project}` after any change on disk; the UI reloads.
- A feature whose folder exists in main's `backlog/` counts as merged: it is in the archive, not on the board, even if its worktree still exists.
- An invalid feature or phase carries `error` (a string); valid ones have no `error`.
- Config: `<app_config_dir>/config.json` holds `{"repo_dir": "...", "terminal_commands": {"<Project>": "aicode"}}`. No store plugin. The terminal command is per machine, so it lives in the config, not in `meta.md`.
- Watching (`notify`): recursive on `<worktree>/backlog` for each project and feature worktree, plus non-recursive on the repos folder for new folders. Debounce about 150 ms, rescan the affected project, emit `change`. Never watch whole worktrees (`node_modules`, `target`).
- `tauri.conf.json`: `frontendDist: "../web"`, `withGlobalTauri: true`, no `devUrl`. Capabilities: core defaults plus `dialog:allow-open`.

## 7. UI

- `web/api.js` stays the only module that talks to the backend, now through `window.__TAURI__.core.invoke` and `window.__TAURI__.event.listen`.
- No repos folder set: a screen with a button that opens the native folder picker (`dialog.open({directory: true})`), then `set_repo_dir`. The header can change it later.
- Header: pick a project, create one (name, description).
- Project screen tabs: **Board** (open features in the sidebar, phases in four columns) and **Archive** (merged features, phases as an ordered list without status).
- Create feature form: name, description. The new worktree path is shown, not editable.
- Cards are read-only; no drag and drop.
- Invalid features and phases show an error icon next to the title, with the error on hover (see section 2).
- URL hash: `#/projects/<name>/features/<name>` and `#/projects/<name>/archive`.

### Terminal

- Each project can have a terminal command (for example `aicode` for web app projects, `aicodetauri` for desktop app projects). The header edits it for the current project (`set_terminal_command`).
- In the feature view, a **Terminal** button replaces the board with a terminal (xterm.js); a **Backlog** button switches back. The button is hidden when the project has no command.
- The process runs in a PTY with the feature worktree as its working directory and `TERM=xterm-256color`. On macOS and Linux it runs as `$SHELL -l -c '<command>'` (falling back to `/bin/sh`), so the user's login `PATH` applies; on Windows as `cmd /c <command>` through ConPTY. The command is the user's own config, so it runs through a shell on purpose, unlike git.
- One process per feature, kept in a map in Tauri state. It keeps running when the user switches to the backlog or another feature. The UI keeps one xterm instance per feature and reattaches it; `terminal_open` on a running process only swaps the output channel.
- Output goes over a Tauri `Channel` as raw bytes, written to xterm as `Uint8Array`, so multibyte characters split across reads stay intact.
- When the process exits, the event `terminal_exit` with `{project, feature, code}` fires; the terminal shows the exit code and the Terminal button starts a new process.
- All processes are killed when the app quits.

## 8. Export from SQLite

`scripts/export-db.js` (one-off, Node with `node:sqlite`) reads `data/slipway.db` and writes `export/`, laid out like the repos folder (`export/` goes into `.gitignore`):

- `export/<Project>/backlog/meta.md`
- `export/<Project>-<feature>/backlog/<feature>/meta.md`
- phases as `<10 * rank>-<slug>.md`, ranked by `(position, id)`
- Names that are not valid folder names are slugged and reported. Old `path` and `metadata` values are dropped.

You then move the files into the real repo folders and check them with `slipway check`. The export creates no git repos.

## 9. Tests

- `cargo test`: every test makes its own temp repos folder with real git repos and worktrees (`GIT_AUTHOR_*`/`GIT_COMMITTER_*` env set), never the real repo. A shared fixture helper lives in `slipway-core` tests.
- `slipway-core`: names, parsing, validation, ordering, line endings, scan (open, merged, invalid features), atomic write, status rewrite keeps the body, git create operations and conflicts, watcher calls back after a file edit and after a new worktree folder.
- `slipway-cli`: runs `env!("CARGO_BIN_EXE_slipway")`; `check` exit codes and output, `status`, `hook` (exit 2 with errors for a bad backlog file, exit 0 for a file outside `backlog/`).
- `src-tauri`: no own tests; the commands are thin.
- `tests/ui/`: `node:test` over WebDriver (`tauri-driver`, port 4444) with `fetch`, no dependencies: folder picker screen (repos folder set through the config file), board, archive tab, error icons, create forms, terminal (a fake command such as `echo ready; cat`: output shows, typed input echoes, switching to the backlog and back keeps the process and its output, exit shows the code). Linux only: macOS has no WebDriver for WKWebView.
- Export script: one `node:test` on a small temp DB.

## 10. Phases

Each phase is one session and one or more commits on `main`. After each phase, all tests that exist so far pass. Each phase updates the README and CLAUDE.md for what it changes. Phases 1 to 4 only add files: the Node app (`npm start`) keeps working until phase 5.

### Phase 1: workspace, parser and scanner

- Root `Cargo.toml` workspace and `crates/slipway-core`, read side only: names, frontmatter and phase parsing, validation, ordering, scan of a repos folder (section 1), `error` on invalid phases and features, merged versus open features.
- Tests with the shared git fixture helper.
- Done when: `cargo test` scans a fixture with open, merged and invalid features and gets the expected structure.

### Phase 2: CLI and agent hook

- `slipway-core`: atomic write and the status rewrite.
- `crates/slipway-cli` with `check`, `status` and `hook` (section 5), and their tests.
- README: install, CLI, hook `settings.json` entry, CLAUDE.md snippet for projects.
- Done when: agents use the CLI and hook on real feature worktrees.

### Phase 3: export from SQLite

- `scripts/export-db.js` (section 8); `export/` in `.gitignore`; one test.
- Done when: the real `data/slipway.db` exports and `slipway check` passes on the output. Move the files into real repos before phase 5, because the Tauri app does not read the DB.

### Phase 4: Tauri shell and commands

- `src-tauri`: Tauri v2 app in the workspace, `tauri.conf.json` and capabilities (section 6), config file, dialog plugin, read commands (`get_repo_dir`, `set_repo_dir`, `list_projects`, `list_features`, `get_feature`, `get_archive`).
- `package.json`: `@tauri-apps/cli` dev dependency and a `tauri` script. In the container, `npm install --no-save` its `linux-arm64-gnu` binding instead of reinstalling (`node_modules` is shared with the Mac).
- Done when: `npm run tauri dev` opens a window and the commands answer from the browser devtools console. The old UI in that window does not work yet; `npm start` is still the app.

### Phase 5: UI on Tauri, read-only cutover

- `web/api.js` over `invoke` and `listen`; repos folder screen; project picker; Board and Archive tabs; read-only cards; invalid phases in Blocked; error icons with hover; URL hash routes. Remove the edit forms, drag and drop and the id-based routes.
- Remove `server/`, `web/shared/rules.js`, `tests/server.js`, `tests/api.test.js`, the Playwright tests and the `start` script.
- `tests/ui/` over `tauri-driver` (section 9).
- README: rewritten for the app (layout, file format, CLI, building); the design constraints section is replaced. CLAUDE.md: container section for `cargo test`, `npm run tauri dev` and the UI tests.
- Done when: the app shows real projects from the picked repos folder, and a reload shows files edited by hand.

### Phase 6: create projects and features

- `slipway-core`: git lookup and the create operations (section 3) with tests.
- `create_project` and `create_feature` commands; create forms (the feature form shows the worktree path); UI tests for both forms.
- Done when: a project and a feature created in the app show up as a git repo and a worktree on disk, and on the board.

### Phase 7: live updates and wrap-up

- `slipway-core` watcher (section 6) with tests; the app emits `change`, and the UI reloads on it.
- Done when: an agent's edit in a worktree shows on the open board without a reload.

### Phase 8: terminal

- `portable-pty` in `src-tauri`; `set_terminal_command`, the `terminal_*` commands and `terminal_exit` (section 6); `terminal_command` in `list_projects`.
- Vendored xterm.js; the command field in the header; the Terminal and Backlog buttons in the feature view (section 7); UI tests for the terminal.
- Final README and CLAUDE.md pass; delete `PLAN.md`.
- Done when: `aicode` starts in a feature worktree from the app, a chat with Claude Code works, and it keeps running while the user looks at the backlog.

## Known limits

- The CLI must be on the agent's `PATH`. An agent in a container needs it built for the container (`cargo install` there); otherwise hand edits plus the error icons in the app still work.
- Worktrees outside the repos folder, or not named `<Project>-<feature>`, are not found.
- UI tests run only on Linux (WebKitGTK). WKWebView (macOS) and WebView2 (Windows) are checked by hand: the folder picker, git lookup from a Finder or Start menu launch, and file watching.
- macOS asks for folder access the first time the app reads a repos folder under `~/Documents`, `~/Desktop` or `~/Downloads`. A sandboxed build (Mac App Store) cannot read arbitrary folders; distribute unsandboxed.
- Code signing, notarization, installers and auto-update are out of scope.
- Terminal: reloading the webview loses the terminal's screen contents; the process keeps running and new output shows after reattaching. Clipboard keys (Cmd+C/V in WKWebView), image paste into Claude Code and ConPTY on Windows are checked by hand.
