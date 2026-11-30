# Contributing to Slipway

User-facing behavior is documented in [README.md](README.md). This file covers the code, the tests and the backend details.

## Setup

Needs a Rust toolchain, Node.js 22 or later and the Tauri system dependencies (WebKitGTK on Linux).

```sh
npm install                              # once: @tauri-apps/cli
npm run tauri dev                        # run the app
npx tauri build                          # release build and installers
```

The app has no `devUrl` and no build step: it loads `web/` directly.

## Tests

```sh
cargo test        # slipway-core; needs git
npm run test:ui   # builds the debug app (`tauri build --debug --no-bundle`), then drives it with tauri-driver; Linux only
```

The UI tests need `tauri-driver` (`cargo install tauri-driver`), `WebKitWebDriver` and a display. They start `tauri-driver` on port 4444 with a temp `XDG_CONFIG_HOME`, and make a temp repos folder with real git repos and worktrees. The terminal tests run a fake command (`pwd; echo ready; cat; exit 3`) and type with WebDriver key actions.

UI tests run only on Linux (WebKitGTK). WKWebView (macOS) and WebView2 (Windows) are checked by hand: the folder picker, git lookup from a Finder or Start menu launch, file watching, the terminal (clipboard keys, Cmd+C/V in WKWebView, image paste into Claude Code, ConPTY on Windows), and the window chrome (the traffic lights' position on macOS; edge resizing, the shadow and drag under the window manager on Windows and Linux).

## Project layout

```
Cargo.toml             # workspace: crates/*, src-tauri
crates/slipway-core/   # names, phase parsing, validation, scan, atomic write, CLAUDE.md instructions, git create, watcher; no Tauri
src-tauri/             # Tauri v2 app: config file, commands over slipway-core, `change` event, terminals (portable-pty)
                       # tauri.macos.conf.json: native window buttons over the sidebar's top row on macOS, replacing the window settings
web/index.html         # single page, loaded by the app; no build step
web/app.js             # UI state, routes, sidebar, board, create forms, terminal view
web/api.js             # the only module that talks to the backend (invoke, listen, dialog, channels)
web/style.css
web/vendor/xterm/      # xterm.js and its fit addon, vendored UMD builds; versions in VERSIONS
web/vendor/marked/     # marked (markdown renderer), vendored UMD build; version in VERSIONS
tests/ui/              # UI tests over tauri-driver
backlog/               # Slipway's own backlog, in its own format
```

`src-tauri` has no tests of its own (the commands are thin) and is not a default workspace member. Replace the vendored builds from npm; do not edit them.

## Details

### Names

Project and feature folder names: `^[A-Za-z0-9][A-Za-z0-9._-]*$`, no `..`, not ending in `.lock` or `.`, and not a Windows reserved name. A feature's folder name is the worktree folder name minus `<Project>-`, and also its branch name. Before slugging a feature name, letters that do not lose their accent by Unicode decomposition are mapped (`ł` to `l`, `ß` to `ss`, `æ` to `ae`, `ø` to `o`, `đ` to `d`, `œ` to `oe`), and tabs and runs of spaces become one space. A `meta.md` without a `# ` heading gets its name from the folder name: first letter uppercased, dashes replaced by spaces.

### Instructions block

The `<!-- slipway -->` and `<!-- /slipway -->` markers count only at the start of a line; a mention elsewhere does not count. A block added before the end marker existed runs to the end of the file. **Edit description** adds the name heading to a `meta.md` without one. With **Also replace them in all open features**, a symlinked `CLAUDE.md` has the link's target rewritten. The instructions text must not be empty or contain the markers. Text equal to the default is not stored, so a newer default applies to it.

### Watching

The app watches `backlog/` in each folder of the repos folder recursively, a folder without `backlog/` yet non-recursively (to pick up a new one), and the repos folder itself for new folders; never whole worktrees, so `node_modules` or `target` churn is not watched (on macOS FSEvents still delivers it to the app, which drops it). It emits a `change` event with `{project}` about 150 ms after files settle, and the UI reloads. It also rereads the files when its window gets focus or the page reloads. Moving the repos folder in `config.json` by hand moves the watcher too.

### Terminal

The process runs in a PTY in the feature worktree with `TERM=xterm-256color`: on macOS and Linux as `$SHELL -l -i -c '<command>'` (falling back to `/bin/sh`); on Windows as `cmd /c <command>` through ConPTY. The command is the user's own config, so unlike git it runs through a shell on purpose.

### Git

Git runs as the `git` binary without a shell. The project's first commit is `git commit --allow-empty -m "Initialize <Project>"`: backlog files go in with the code. A feature is refused if the folder or branch exists, the feature is already merged, or the name is empty, longer than 100 characters or not one line. Merge runs `git -C <repos>/<Project> merge --squash <feature>` and `git commit -m "<feature name>"`. An empty `user.name` makes the project commit fail.

### Config and window state

`<app_config_dir>/config.json`:

```json
{"repo_dir": "...", "terminal_commands": {"<Project>": "claude"}, "instructions": "...", "last_project": "<Project>",
 "views": {"<Project>": {"feature": "<feature>", "phases": {"<feature>": "10-schema.md"}, "expanded": ["<feature>"]}}}
```

The Archive tab saves only the project. A feature's saved feature, phase and expanded state are cleared once it is no longer open: merged, or its worktree removed. A merged feature keeps its expanded description only until the app restarts. Closing the phase panel forgets the phase. The window state is in `.window-state.json` in the same folder.

### URL routes

`#/projects/<name>/features/<name>` and `#/projects/<name>/archive/<name>`. `#/projects/<name>` selects the last open feature shown in the project (the first one if there is none), `#/projects/<name>/archive` the first merged one.

### Commands

Callable from the devtools console with `window.__TAURI__.core.invoke(name, args)`. Errors reject with a string.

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
| `list_features` | `project` | open features `[{name, title, description, path, error?, phases: [{status, error}]}]`; `title` is the feature's name, `name` its folder; drops the saved feature, phases and expanded state of features no longer open (merged or removed) |
| `create_feature` | `project, name, title, description` | path of the new worktree, with `# <title>` in `meta.md` and the `CLAUDE.md` instructions; error if the folder or branch exists, the title is empty, over 100 characters or not one line, or the description is empty |
| `get_feature` | `project, feature` | open feature with `title`, `open_phase?` (the saved open phase's file), `description_expanded?` (true when its description was left expanded) and `phases: [{file, name, description, status, updated_at, error?}]` in order |
| `set_feature_description` | `project, feature, description` | rewrites the open feature's `meta.md`, keeping its title heading, and adds the `CLAUDE.md` instructions if missing; error if the description is empty |
| `get_archive` | `project` | merged features with `title` and `phases` in order, without `status` |
| `get_instructions` | | the `CLAUDE.md` instructions text, without the markers |
| `set_instructions` | `text, apply` | saves the text for new features; with `apply`, replaces the block in every open feature of every project. `{updated, errors}`: the number of features updated and `"<project>/<feature>: <error>"` for each failure; error if the text is empty or contains a marker |
| `merge_feature` | `project, feature` | squashes the open feature into one commit on `main` named after its title, kills its terminal and removes its worktree; error with git's message, or `merged, but the worktree was not removed: ...`, after which the feature is in the Archive and the worktree is removed by hand |

Events: `change` with `{project}` after a change on disk, and `terminal_exit` with `{project, feature, id, code}` when a terminal process exits.
