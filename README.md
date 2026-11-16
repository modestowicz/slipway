# Slipway

A desktop kanban board (Tauri v2, macOS, Windows, Linux) for the implementation phases of features developed in git worktrees.
The data is markdown files inside each project's worktrees. An agent working in a worktree reads and writes them with its own file editing tools; the app is a view on top of them, and also creates projects and features (git repos and worktrees).

Hierarchy: **project** (main git worktree) → **feature** (working worktree, one branch) → **phase** (implementation step, one file).
Phase status is one of `todo`, `inprogress`, `blocked`, `done`.

## Folder layout

The **repos folder** holds every project and feature worktree side by side. You pick it in the app.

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
- A project is a folder whose `.git` is a directory and which has `backlog/meta.md`. Other folders are ignored.
- A feature worktree is a folder whose `.git` is a file pointing into `<Project>/.git/worktrees/`.
- A feature whose folder exists in main's `backlog/` counts as merged: it is in the archive, not on the board, even if its worktree still exists.
- Names: `^[A-Za-z0-9][A-Za-z0-9._-]*$`, no `..`, not ending in `.lock` or `.`, and not a Windows reserved name.

## File format

`meta.md` (project or feature): the whole file is the description, no frontmatter. A feature description must be non-empty.

Phase file `<number>-<slug>.md`:

```markdown
---
status: inprogress
---
# Backend

Schema and handlers
```

- Order = the leading number, compared as a number. Ties sort by file name.
- Name = the first `# ` heading. Description = everything after it.
- `status` is the only frontmatter field. No frontmatter or no `status` means `todo`.
- Files are UTF-8, with `\n` or `\r\n` line endings.

Invalid files are shown, never hidden: a small error icon next to the title, with the error on hover. An invalid phase goes in the Blocked column whatever its status. A phase without a `# ` heading uses its file name as its name.

## CLI for agents

`slipway` checks backlog files in a feature worktree and sets phase status. It works on files only and does not need the app.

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

## Desktop app

Needs a Rust toolchain, Node.js and the Tauri system dependencies (WebKitGTK on Linux).

```sh
npm install                              # once: @tauri-apps/cli
npm run tauri dev                        # run the app
npx tauri build                          # release build and installers
```

The first start shows a button that opens the native folder picker for the repos folder; the **Repos folder** button in the header changes it later.
The project screen has two tabs: **Board** (open features in the sidebar, phases in four status columns) and **Archive** (merged features, phases as an ordered list without status). Cards are read-only. **Edit description** under a feature's description rewrites its `meta.md`.
**New project** in the header and **New feature** in the sidebar open a create form (name, description; the feature form shows the new worktree path). Errors, including git's stderr, show in the form.
URL hash routes: `#/projects/<name>/features/<name>` and `#/projects/<name>/archive`.
The board updates live: the app watches the repos folder and emits a `change` event with `{project}` about 150 ms after files settle, and the UI reloads. It also rereads the files when its window gets focus or the page reloads.
It watches `backlog/` in each folder of the repos folder recursively, a folder without `backlog/` yet non-recursively (to pick up a new one), and the repos folder itself for new folders; never whole worktrees, so `node_modules` or `target` churn is not watched (on macOS FSEvents still delivers it to the app, which drops it).

### Terminal

Each project can have a terminal command, for example `aicode`, set in the **Terminal** field in the header (empty removes it). In a feature view, the **Terminal** button replaces the board with a terminal (xterm.js) running that command; **Backlog** switches back. The buttons show only when the project has a command.

- The process runs in a PTY in the feature worktree with `TERM=xterm-256color`: on macOS and Linux as `$SHELL -l -i -c '<command>'` (falling back to `/bin/sh`), so your login `PATH` and `.zshrc`/`.bashrc` (aliases, functions, `PATH`) apply; on Windows as `cmd /c <command>` through ConPTY. The command is your own config, so unlike git it runs through a shell on purpose.
- One process per feature. It keeps running while you look at the backlog or another feature, and the terminal keeps its screen.
- When it exits, the terminal shows the exit code. It stays ended until you click **Terminal**, which starts a new process.
- All processes are killed when the app quits.

Creating, the only git writes Slipway makes:

- Project: `git init -b main <repos>/<Project>`, write `backlog/meta.md`, `git commit --allow-empty -m "Initialize <Project>"`. The commit is empty; backlog files go in with the code. If a step fails, the new folder is removed.
- Feature: `git -C <repos>/<Project> worktree add -b <feature> <repos>/<Project>-<feature> main`, write `backlog/<feature>/meta.md`. Refused if the folder or branch exists, or the feature is already merged.
- Git runs as the `git` binary without a shell, so your git config applies (an empty `user.name` makes the project commit fail). It is looked up in `PATH`, then `/opt/homebrew/bin`, `/usr/local/bin` and `/usr/bin`, since an app started from Finder or the Dock does not get the shell's `PATH`.
- The app never deletes projects or features; remove them with git.

The repos folder and the terminal commands are stored in `<app_config_dir>/config.json` as `{"repo_dir": "...", "terminal_commands": {"<Project>": "aicode"}}` (on Linux `~/.config/com.modestowicz.slipway/`). The terminal command is per machine, so it is not in `meta.md`. The file is read on every command, so a hand edit applies at once, and the watcher moves to the new folder.

Commands, callable from the devtools console with `window.__TAURI__.core.invoke(name, args)`. Errors reject with a string.

| Command | Args | Result |
|---|---|---|
| `get_repo_dir` | | path or `null` |
| `set_repo_dir` | `path` | saves it and watches it; error if it is not an absolute path to a folder. A broken config file is replaced |
| `list_projects` | | `[{name, description, terminal_command?}]` |
| `set_terminal_command` | `project, command` | saves it in the config; empty removes it |
| `terminal_open` | `project, feature, cols, rows, onData` | starts the process unless one runs for this feature (then it only resizes the PTY), and streams its output as raw bytes (`ArrayBuffer`) to the `onData` channel, replacing an earlier channel. The exit code note comes last on the channel. Returns the process id |
| `terminal_write` | `project, feature, data` | sends input bytes (an array of numbers) to the process |
| `terminal_resize` | `project, feature, cols, rows` | resizes the PTY |
| `create_project` | `name, description` | path of the new repo; error if the folder exists |
| `list_features` | `project` | open features `[{name, description, path, error?}]` |
| `create_feature` | `project, name, description` | path of the new worktree; error if the folder or branch exists or the description is empty |
| `get_feature` | `project, feature` | open feature with `phases: [{file, name, description, status, updated_at, error?}]` in order |
| `set_feature_description` | `project, feature, description` | rewrites the open feature's `meta.md`; error if the description is empty |
| `get_archive` | `project` | merged features with `phases` in order, without `status` |

Events: `change` with `{project}` after a change on disk, and `terminal_exit` with `{project, feature, id, code}` when a terminal process exits.

## Tests

```sh
cargo test        # slipway-core and slipway-cli; needs git
npm run test:ui   # builds the debug app (`tauri build --debug --no-bundle`), then drives it with tauri-driver; Linux only
```

The UI tests need `tauri-driver` (`cargo install tauri-driver`), `WebKitWebDriver` and a display. They start `tauri-driver` on port 4444 with a temp `XDG_CONFIG_HOME`, and make a temp repos folder with real git repos and worktrees. The terminal tests run a fake command (`pwd; echo ready; cat; exit 3`) and type with WebDriver key actions.

## Project layout

```
Cargo.toml             # workspace: crates/*, src-tauri
crates/slipway-core/   # names, phase parsing, validation, scan, check, atomic write, status rewrite, git create, watcher; no Tauri
crates/slipway-cli/    # `slipway` binary: check, status, hook
src-tauri/             # Tauri v2 app: config file, commands over slipway-core, `change` event, terminals (portable-pty)
web/index.html         # single page, loaded by the app; no build step
web/app.js             # UI state, routes, board, archive, create forms, terminal view
web/api.js             # the only module that talks to the backend (invoke, listen, dialog, channels)
web/style.css
web/vendor/xterm/      # xterm.js and its fit addon, vendored UMD builds; versions in VERSIONS
tests/ui/              # UI tests over tauri-driver
```

`src-tauri` has no tests of its own (the commands are thin) and is not a default workspace member. `portable-pty` stays in `src-tauri`, so the CLI builds without it.

## Known limits

- The CLI must be on the agent's `PATH`. An agent in a container needs it built there (`cargo install`); otherwise hand edits plus the error icons in the app still work.
- Worktrees outside the repos folder, or not named `<Project>-<feature>`, are not found.
- UI tests run only on Linux (WebKitGTK). WKWebView (macOS) and WebView2 (Windows) are checked by hand: the folder picker, git lookup from a Finder or Start menu launch, file watching, and the terminal.
- macOS asks for folder access the first time the app reads a repos folder under `~/Documents`, `~/Desktop` or `~/Downloads`. A sandboxed build (Mac App Store) cannot read arbitrary folders; distribute unsandboxed.
- Code signing, notarization, installers and auto-update are out of scope.
- Terminal: reloading the webview loses the terminal's screen; the process keeps running, and new output shows after **Terminal** reattaches. Clipboard keys (Cmd+C/V in WKWebView), image paste into Claude Code and ConPTY on Windows are checked by hand. A background process that keeps the PTY open delays the exit message until it ends.
