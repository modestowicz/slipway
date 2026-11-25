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
│       └── old-feature/              # merged feature, shown under Archive
│           ├── meta.md
│           └── 10-backend.md
└── Example-new-feature/              # feature = worktree, branch new-feature
    └── backlog/
        └── new-feature/
            ├── meta.md               # feature name, description and plan
            ├── 10-schema.md
            └── 20-backend.md
```

- Project name = folder name. A feature's folder name = worktree folder name minus `<Project>-`; it is also the branch name, derived from the feature's name when it is created. The feature's name is display only.
- A project is a folder whose `.git` is a directory and which has `backlog/meta.md`. Other folders are ignored.
- A feature worktree is a folder whose `.git` is a file pointing into `<Project>/.git/worktrees/`.
- A feature whose folder exists in main's `backlog/` counts as merged: it is in the archive, not on the board, even if its worktree still exists.
- Names: `^[A-Za-z0-9][A-Za-z0-9._-]*$`, no `..`, not ending in `.lock` or `.`, and not a Windows reserved name.

## File format

`meta.md` (project or feature): no frontmatter. A project's whole file is its description. A feature's file starts with a `# Name` heading, the feature's name, then a blank line and the description; without a `# ` heading on its first line, the name comes from the folder name (first letter uppercased, dashes replaced by spaces, `old-feature` gives `Old feature`) and the whole file is the description. A feature description must be non-empty.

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

## Claude Code instructions

Creating a feature, and saving its description, adds a block of instructions to `CLAUDE.md` in the feature worktree (the file is created if missing). The block runs from `<!-- slipway -->` to `<!-- /slipway -->`, each at the start of a line (a mention elsewhere does not count), and is added only once; delete the whole block to have it added again. A block added before the end marker existed runs to the end of the file. The default block (`## Backlog`) tells the agent where its backlog files are and their format (`meta.md` starts with the feature's `# Name` heading, which the agent keeps), how to write a plan into them and commit it once all questions are answered, and how to implement it: phase by phase, each with a documented result, a review table and its own commit, blocking a phase on an unfixable problem, needed user input or more than 25% of the 5-hour usage window, and adding a `WARNING:` to `meta.md` for changes that could harm the host machine. It is not feature-specific: it is committed with the feature, and features created from `main` after the merge already have it. The agent edits the backlog files directly, and the app shows invalid files with an error icon.

**Instructions** in the header edits the block's text (without the markers) for new features. With **Also replace them in all open features of all projects** checked, saving also replaces the block in `CLAUDE.md` of every open feature in the repos folder, or adds it where missing; merged features and the projects' main checkouts are left alone, and the changes are left uncommitted. Through a symlinked `CLAUDE.md`, the link's target is rewritten. The text must not be empty or contain the markers. Text equal to the default is not stored, so a newer default applies to it.

## Desktop app

Needs a Rust toolchain, Node.js and the Tauri system dependencies (WebKitGTK on Linux).

```sh
npm install                              # once: @tauri-apps/cli
npm run tauri dev                        # run the app
npx tauri build                          # release build and installers
```

The header is the window's title bar: drag its empty space to move the window, double-click it to maximize. Its top row is a thin strip for the window buttons: on macOS the native traffic lights sit at its left end; on Windows and Linux the window has no native title bar, and the strip has the logo at its left end and minimize, maximize and close buttons at its right end. Below it, one line holds the logo (macOS only), the **Project** and **Terminal** fields and the **New project**, **Instructions** and **Repos folder** buttons (it wraps in a narrow window).
The window reopens at its last size, position and maximized state (saved in `.window-state.json` in the app config folder; on Wayland not the position).
The first start shows a button that opens the native folder picker for the repos folder; the **Repos folder** button in the header changes it later.
The sidebar has two tabs: **Backlog** (open features by name, with their worktree path and **New feature**) and **Archive** (merged features by name, with their phase count). The selected feature shows on the right: its description and a board of its phases, in four status columns for an open feature. The description shows its first 4 lines, with **Show more** / **Show less** under it when it is longer; an open feature keeps the choice across restarts, a merged one until the app restarts. A merged feature is read-only: one **Done** column holds all its phases in order, without **Edit description**, **Merge** or the terminal. Descriptions (feature and phase) render as markdown, with single newlines kept as line breaks; raw HTML and images in them show as text, and links do not open (the URL shows on hover). Cards are read-only and show the first 3 lines of the phase description. Clicking a card opens its details in a panel that grows out of the card's column to the board's width, pushing the columns on its left out to the left and those on its right out to the right: name, status, file, last change, error and the whole description; the chevron button at its top left shrinks it back into its column and brings the columns back. **Edit description** under a feature's description rewrites its `meta.md`, keeping the name heading (and adding it to a `meta.md` without one). **Merge** next to it, enabled once the feature has phases, all **Done** and none with an error, asks for confirmation, squashes the feature into one commit on `main` named after the feature, removes its worktree and opens the Archive; git's error shows in the dialog.
**New project** in the header and **New feature** in the sidebar open a create form (name, description). A project name is its folder name. A feature name is free text, one line of at most 100 characters; the **Worktree** field shows the new worktree path as it is typed, with the folder and branch name derived from the name: accents dropped, lowercased, each run of other characters than `a-z0-9` replaced by `-`, `-` trimmed at both ends (`Café crème!` gives `cafe-creme`). A name without a Latin letter or digit is refused. Letters that do not lose their accent this way are mapped first (`ł` to `l`, `ß` to `ss`, `æ` to `ae`, `ø` to `o`, `đ` to `d`, `œ` to `oe`); tabs and runs of spaces in the name become one space. Errors, including git's stderr, show in the form.
URL hash routes: `#/projects/<name>/features/<name>` and `#/projects/<name>/archive/<name>`. `#/projects/<name>` selects the last open feature shown in the project (the first one if there is none), `#/projects/<name>/archive` the first merged one.
The app remembers its view in the config: it starts on the last shown project, a project opens on its last shown open feature, and an open feature reopens the phase panel that was open when it lost focus (closing the panel forgets it), with its description expanded or collapsed as it was left. The Archive tab saves only the project. A feature's saved feature, phase and expanded state are cleared once it is no longer open: merged into the archive, or its worktree removed.
The board updates live: the app watches the repos folder and emits a `change` event with `{project}` about 150 ms after files settle, and the UI reloads. It also rereads the files when its window gets focus or the page reloads.
It watches `backlog/` in each folder of the repos folder recursively, a folder without `backlog/` yet non-recursively (to pick up a new one), and the repos folder itself for new folders; never whole worktrees, so `node_modules` or `target` churn is not watched (on macOS FSEvents still delivers it to the app, which drops it).

### Terminal

Each project can have a terminal command, for example `aicode`, set in the **Terminal** field in the header (empty removes it). In a feature view, the **Terminal** button replaces the board with a terminal (xterm.js) running that command; **Backlog** switches back. The buttons show only for an open feature, when the project has a command.

- The process runs in a PTY in the feature worktree with `TERM=xterm-256color`: on macOS and Linux as `$SHELL -l -i -c '<command>'` (falling back to `/bin/sh`), so your login `PATH` and `.zshrc`/`.bashrc` (aliases, functions, `PATH`) apply; on Windows as `cmd /c <command>` through ConPTY. The command is your own config, so unlike git it runs through a shell on purpose.
- One process per feature. It keeps running while you look at the backlog or another feature, and the terminal keeps its screen and scroll position.
- When it exits, the terminal shows the exit code. It stays ended until you click **Terminal**, which starts a new process.
- All processes are killed when the app quits.

Creating and merging, the only git writes Slipway makes:

- Project: `git init -b main <repos>/<Project>`, write `backlog/meta.md`, `git commit --allow-empty -m "Initialize <Project>"`. The commit is empty; backlog files go in with the code. If a step fails, the new folder is removed.
- Feature: `git -C <repos>/<Project> worktree add -b <feature> <repos>/<Project>-<feature> main`, write `backlog/<feature>/meta.md` with the `# Name` heading and the instructions in `CLAUDE.md`. Refused if the folder or branch exists, the feature is already merged, or the name is empty, longer than 100 characters or not one line.
- Merge: refused unless every phase is `done`, the main worktree is on `main` with no uncommitted changes to tracked files and no merge in progress, and the feature worktree is on its branch with no uncommitted or untracked changes. Then `git -C <repos>/<Project> merge --squash <feature>` and `git commit -m "<feature name>"`: one commit on `main`, named after the feature (your git config applies, hooks and commit signing included; signing that asks for a passphrase in a terminal fails); if either fails, `git reset --merge`. Then the feature's terminal process is killed and `git worktree remove <repos>/<Project>-<feature>` runs, without `--force`. The branch is kept; git does not see it as merged, so removing it by hand needs `git branch -D`.
- Git runs as the `git` binary without a shell, so your git config applies (an empty `user.name` makes the project commit fail). It is looked up in `PATH`, then `/opt/homebrew/bin`, `/usr/local/bin` and `/usr/bin`, since an app started from Finder or the Dock does not get the shell's `PATH`.
- The app never deletes projects or branches. The only folder it removes is a merged feature's worktree.

The repos folder, the terminal commands, edited instructions and the last view are stored in `<app_config_dir>/config.json` as `{"repo_dir": "...", "terminal_commands": {"<Project>": "aicode"}, "instructions": "...", "last_project": "<Project>", "views": {"<Project>": {"feature": "<feature>", "phases": {"<feature>": "10-schema.md"}, "expanded": ["<feature>"]}}}` (on Linux `~/.config/com.modestowicz.slipway/`). The terminal command is per machine, so it is not in `meta.md`. The file is read on every command, so a hand edit applies at once, and the watcher moves to the new folder.

Commands, callable from the devtools console with `window.__TAURI__.core.invoke(name, args)`. Errors reject with a string.

| Command | Args | Result |
|---|---|---|
| `get_repo_dir` | | path or `null` |
| `set_repo_dir` | `path` | saves it and watches it; error if it is not an absolute path to a folder. A broken config file is replaced |
| `list_projects` | | `[{name, description, terminal_command?, last_feature?, last?}]`; `last` is true on the last opened project |
| `set_terminal_command` | `project, command` | saves it in the config; empty removes it |
| `set_last_project` | `project` | saves the project the app opens on start |
| `set_last_feature` | `project, feature` | saves the feature the project opens on |
| `set_open_phase` | `project, feature, phase` | saves the open phase's file name for the feature; null removes it |
| `set_description_expanded` | `project, feature, expanded` | saves whether the feature's description is expanded |
| `terminal_open` | `project, feature, cols, rows, onData` | starts the process unless one runs for this feature (then it only resizes the PTY), and streams its output as raw bytes (`ArrayBuffer`) to the `onData` channel, replacing an earlier channel. The exit code note comes last on the channel. Returns the process id |
| `terminal_write` | `project, feature, data` | sends input bytes (an array of numbers) to the process |
| `terminal_resize` | `project, feature, cols, rows` | resizes the PTY |
| `create_project` | `name, description` | path of the new repo; error if the folder exists |
| `list_features` | `project` | open features `[{name, title, description, path, error?}]`; `title` is the feature's name, `name` its folder; drops the saved feature, phases and expanded state of features no longer open (merged or removed) |
| `create_feature` | `project, name, title, description` | path of the new worktree, with `# <title>` in `meta.md` and the `CLAUDE.md` instructions; error if the folder or branch exists, the title is empty, over 100 characters or not one line, or the description is empty |
| `get_feature` | `project, feature` | open feature with `title`, `open_phase?` (the saved open phase's file), `description_expanded?` (true when its description was left expanded) and `phases: [{file, name, description, status, updated_at, error?}]` in order |
| `set_feature_description` | `project, feature, description` | rewrites the open feature's `meta.md`, keeping its title heading, and adds the `CLAUDE.md` instructions if missing; error if the description is empty |
| `get_archive` | `project` | merged features with `title` and `phases` in order, without `status` |
| `get_instructions` | | the `CLAUDE.md` instructions text, without the markers |
| `set_instructions` | `text, apply` | saves the text for new features; with `apply`, replaces the block in every open feature of every project. `{updated, errors}`: the number of features updated and `"<project>/<feature>: <error>"` for each failure; error if the text is empty or contains a marker |
| `merge_feature` | `project, feature` | squashes the open feature into one commit on `main` named after its title, kills its terminal and removes its worktree; error with git's message, or `merged, but the worktree was not removed: ...`, after which the feature is in the Archive and the worktree is removed by hand |

Events: `change` with `{project}` after a change on disk, and `terminal_exit` with `{project, feature, id, code}` when a terminal process exits.

## Tests

```sh
cargo test        # slipway-core; needs git
npm run test:ui   # builds the debug app (`tauri build --debug --no-bundle`), then drives it with tauri-driver; Linux only
```

The UI tests need `tauri-driver` (`cargo install tauri-driver`), `WebKitWebDriver` and a display. They start `tauri-driver` on port 4444 with a temp `XDG_CONFIG_HOME`, and make a temp repos folder with real git repos and worktrees. The terminal tests run a fake command (`pwd; echo ready; cat; exit 3`) and type with WebDriver key actions.

## Project layout

```
Cargo.toml             # workspace: crates/*, src-tauri
crates/slipway-core/   # names, phase parsing, validation, scan, atomic write, CLAUDE.md instructions, git create, watcher; no Tauri
src-tauri/             # Tauri v2 app: config file, commands over slipway-core, `change` event, terminals (portable-pty)
                       # tauri.macos.conf.json: native title bar over the header on macOS, replacing the window settings
web/index.html         # single page, loaded by the app; no build step
web/app.js             # UI state, routes, sidebar, board, create forms, terminal view
web/api.js             # the only module that talks to the backend (invoke, listen, dialog, channels)
web/style.css
web/vendor/xterm/      # xterm.js and its fit addon, vendored UMD builds; versions in VERSIONS
web/vendor/marked/     # marked (markdown renderer), vendored UMD build; version in VERSIONS
tests/ui/              # UI tests over tauri-driver
```

`src-tauri` has no tests of its own (the commands are thin) and is not a default workspace member.

## Known limits

- Nothing checks the agent's backlog edits as it makes them: invalid files show only in the app.
- Worktrees outside the repos folder, or not named `<Project>-<feature>`, are not found.
- UI tests run only on Linux (WebKitGTK). WKWebView (macOS) and WebView2 (Windows) are checked by hand: the folder picker, git lookup from a Finder or Start menu launch, file watching, and the terminal.
- macOS asks for folder access the first time the app reads a repos folder under `~/Documents`, `~/Desktop` or `~/Downloads`. A sandboxed build (Mac App Store) cannot read arbitrary folders; distribute unsandboxed.
- Window chrome is checked by hand: the traffic lights' position on macOS; edge resizing, the shadow and drag under the window manager on Windows and Linux. Windows 11 snap layouts on hover of the maximize button are not shown. Double-clicking the header always maximizes, even when the macOS setting says minimize or do nothing.
- Code signing, notarization, installers and auto-update are out of scope.
- Terminal: reloading the webview loses the terminal's screen; the process keeps running, and new output shows after **Terminal** reattaches. Clipboard keys (Cmd+C/V in WKWebView), image paste into Claude Code and ConPTY on Windows are checked by hand. A background process that keeps the PTY open delays the exit message until it ends.
