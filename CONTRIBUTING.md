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
cargo test        # slipway-core (needs git) and slipway-link
npm run test:ui   # builds the debug app (`tauri build --debug --no-bundle`), then drives it with tauri-driver; Linux only
npm run test:site   # the product page: a download link for every release asset, every local link and #fragment resolves
npm run test:phone  # the phone app's route and pairing URL parsing; the phone WASM in Node 22 against slipway-link's test server, skipped until `npm run build:phone`
npm run test:scripts  # scripts/: set-version.mjs on a temp copy of the manifests
npm run test:web  # web/import.js: the import file's checks and prompt
cargo fmt --all -- --check   # formatting, per rustfmt.toml; cargo fmt --all fixes it
```

`rustfmt` ships with the default rustup profile; on a minimal toolchain run `rustup component add rustfmt`.

The UI tests need `tauri-driver` (`cargo install tauri-driver`), `WebKitWebDriver` and a display. They start `tauri-driver` on port 4444 with a temp `XDG_CONFIG_HOME`, and make a temp repos folder with real git repos and worktrees. The terminal tests run a fake command (`pwd; echo ready; cat; exit 3`) and type with WebDriver key actions. The app runs with `SLIPWAY_RELAY=disabled` (read only in debug builds): the phone endpoint binds without relay or address lookup, so the tests need no network.

UI tests run only on Linux (WebKitGTK). WKWebView (macOS) and WebView2 (Windows) are checked by hand: the folder picker, git lookup from a Finder or Start menu launch, file watching, the terminal (clipboard keys, Cmd+C/V in WKWebView, image paste into Claude Code, ConPTY on Windows), and the window chrome (the traffic lights' position on macOS; edge resizing, the shadow and drag under the window manager on Windows and Linux).

## Phone WASM

The phone app's iroh client, built to `phone/pkg/` (not committed):

```sh
rustup target add wasm32-unknown-unknown
sudo apt-get install clang                                # ring compiles C for wasm32; Apple clang has no wasm32 target:
                                                          # on macOS `brew install llvm` and set CC_wasm32_unknown_unknown
                                                          # and AR_wasm32_unknown_unknown to its clang and llvm-ar
cargo install wasm-bindgen-cli --version 0.2.130 --locked # same version as `wasm-bindgen` in Cargo.lock
npm run build:phone                                       # cargo (profile `phone`), wasm-bindgen --target web, wasm-opt (npm binaryen@132)
```

Debian's `binaryen` (108) is too old: its output does not load. The JS API (`phone/pkg/slipway_phone.d.ts`), all async, errors reject with a string:

- `generateKey()`: a new 32-byte phone key.
- `connect(key, addrOrTicket, name?)`: with a pairing ticket (from `#pair=`) pairs as `name`; with a stored address connects as a paired phone. Resolves with a `Session`; `session.address` is the desktop address to store. Rejects with `desktop not reachable` when the dial and hello take over 15 s (`CONNECT_TIMEOUT`).
- `session.call(cmd, args)` (JSON args; a function or symbol rejects), `session.onEvent(callback)` (`{event, payload}`, or `{event: "lagged"}` when events were lost: fetch the view again; each call opens its own subscription), `session.onClose(callback)` (the reason, such as `unpaired`), `session.close()`.
- Call `session.close()` before connecting again or dropping a session: each `connect` binds its own endpoint with the key, and freeing a session does not close its connection.
- `session.terminal(project, feature, cols, rows, onData)`: a `Terminal` with `write(Uint8Array)`, `resize(cols, rows)`, `close()` (detaches) and `exited` (the exit code, or `null` when detached or disconnected).

### Deploy

The phone app is served from GitHub Pages at <https://modestowicz.github.io/slipway/phone/> (`PHONE_URL` in `src-tauri/src/phone.rs`), next to the product page at the site root. See [Pages](#pages) for the workflow.

- Pages sets no headers, so the `Content-Security-Policy` is a `<meta>` tag in `phone/index.html`. It allows only same-site and `data:` images, so remote images in descriptions show on the desktop but not on the phone.
- Pages caches files for 10 minutes. The browser checks `sw.js` past that cache, and the new worker fetches the app shell with `cache: 'reload'`, so it never stores a mix of old and new files.
- Security: whoever controls the GitHub repo or account controls the code the phone runs, and so code that can reach the desktop's feature terminals through a paired phone.

The phone endpoint uses n0's relays and address lookup (`presets::N0`). A browser cannot send UDP, so it only reaches the desktop through a relay: the test server (`cargo run -p slipway-link --example test-server`) runs a local HTTP relay and prints its pairing ticket. Both ends bind with `slipway_link::n0_relays()`, n0's relays without the trailing dot iroh gives their hosts (`euc1-1.relay.n0.iroh.link.`): WebKit rejects the relay's certificate for the dotted name. The phone also strips the dot from the address it dials (`dotless_addr`), so tickets and stored addresses from older desktops work when they carry the relay URL; a relay found through address lookup keeps the dot until the desktop is updated. A configured `relay_url` is made dotless too. The phone's service worker leaves other origins alone, so the relay's `/ping` goes to the network.

## Pages

`.github/workflows/pages.yml` publishes the GitHub Pages site <https://modestowicz.github.io/slipway/>. It runs on a push to `main` that touches `site/`, the phone app, `web/`, `slipway-link` or the build files, after each successful run of `release.yml` (it then deploys `main`'s tip; not on the tag push, so the phone app never goes live before the desktop release), and by hand. It first checks the phone protocol: while `VERSION` in `crates/slipway-link/src/lib.rs` differs from the one in the highest `v*` tag, it fails without deploying, so the phone app never speaks a protocol the released desktop app does not; the new release then deploys it. Without a `v*` tag it skips the check. It runs `npm run build:phone` and writes the short commit hash into `phone/sw.js` as the cache version. Then it publishes `web/` and `phone/` (without `phone/wasm/`), and the contents of `site/` at the site root:

- `/`: the product page (`site/index.html`, `site/style.css`, screenshots in `site/img/`). No build step; it uses `web/icon.svg` by a relative path. Download links point to `releases/latest/download/<name>`, so a release needs no page change.
- `/phone/`: the phone app.
- `/web/`: the desktop UI, which the phone app imports (`web/shared.js`, vendored libraries).

Set the repo's Pages source to GitHub Actions.

## Release

- Tag by milestone, by hand, when `main` holds enough to ship. A merged feature needs no tag.
- Semver before 1.0: a minor bump (`0.Y.0`) for features or a phone protocol change, a patch bump (`0.y.Z`) for fixes only.
- A change of `VERSION` in `crates/slipway-link/src/lib.rs` needs a minor bump and a release right after the merge: until that release is published, [Pages](#pages) fails instead of deploying.

1. `npm run version:set X.Y.Z`: sets `version` in `src-tauri/tauri.conf.json`, `package.json`, `package-lock.json`, the `Cargo.toml` of `src-tauri`, `crates/slipway-core`, `crates/slipway-link` and `phone/wasm`, and `Cargo.lock` (a new crate goes into the script's lists). Commit on `main`.
2. On the Mac: `git push origin main && git tag vX.Y.Z && git push origin vX.Y.Z`.

`.github/workflows/release.yml` builds the app on every platform and publishes a GitHub Release with `--generate-notes` plus `.github/release-notes.md` (how to open the unsigned apps). It fails when the tag is not `v` plus the `tauri.conf.json` version. To rebuild a release's assets, run the workflow by hand with its tag: it replaces the assets on the existing release (or creates it, so a rerun after a failed upload works). The assets have fixed names, and the product page links to them as `https://github.com/modestowicz/slipway/releases/latest/download/<name>`:

- `Slipway-macos-universal.dmg`
- `Slipway-windows-x64-setup.exe`
- `Slipway-linux-x86_64.AppImage`, `Slipway-linux-amd64.deb`
- `Slipway-linux-aarch64.AppImage`, `Slipway-linux-arm64.deb`

Linux builds run on Ubuntu 22.04: an AppImage runs only on a glibc as new as the build's or newer.

## Project layout

```
Cargo.toml             # workspace: crates/*, src-tauri, phone/wasm; profile `phone` for the WASM size
crates/slipway-core/   # names, phase parsing, validation, scan, atomic write, AGENTS.md instructions and CLAUDE.md import, git create, project import, watcher; no Tauri
crates/slipway-link/   # phone protocol over iroh: frames, pairing ticket, client (native and WASM), server with a Handler; no Tauri
                       # examples/test-server.rs: local relay and fake desktop for the phone WASM test
phone/wasm/            # slipway-phone: wasm-bindgen wrapper over the slipway-link client; not a default member
phone/pkg/             # its build output (`npm run build:phone`), not committed
phone/                 # the phone PWA: index.html, app.js (screens), api.js (the only module that talks to the WASM, IndexedDB), route.js (pure, tested), sw.js, manifest, icons
.github/workflows/     # pages.yml: builds the phone app, deploys site/, web/ and phone/ to GitHub Pages; release.yml: builds and publishes a release on a v* tag
.github/release-notes.md # text added to every release: how to open the unsigned apps
site/                  # the product page at the Pages site root: index.html, style.css, img/ (app screenshots); no build step
.cargo/config.toml     # getrandom's browser backend for the wasm32 target
src-tauri/             # Tauri v2 app: config file, commands over slipway-core, `change` event, terminals (portable-pty), phone endpoint (phone.rs)
                       # tauri.macos.conf.json: native window buttons over the sidebar's top row on macOS, replacing the window settings
web/index.html         # single page, loaded by the app; no build step
web/app.js             # UI state, routes, sidebar, board, create forms, terminal view
web/shared.js          # statuses, h(), markdown(), slugify(), featureStatus(), statusDot(), foldable() (the description's Show more / Show less): shared with the phone app
web/api.js             # the only module that talks to the backend (invoke, listen, dialog, channels)
web/import.js          # Import project: the file's JSON Schema, the prompt for an agent, parseImport() (pure, tested in tests/web/)
web/style.css
web/vendor/xterm/      # xterm.js and its fit addon, vendored UMD builds; versions in VERSIONS
web/vendor/marked/     # marked (markdown renderer), vendored UMD build; version in VERSIONS
web/vendor/jsqr/       # jsQR (QR codes from camera frames, for the phone app; iOS has no BarcodeDetector); version in VERSIONS
tests/ui/              # UI tests over tauri-driver
tests/phone/           # the phone app's pure parts, and the phone WASM against the test server; node --test
tests/site/            # the product page's links; node --test
tests/scripts/         # scripts/; node --test
tests/web/             # web/import.js; node --test
scripts/               # set-version.mjs: `npm run version:set X.Y.Z`
backlog/               # Slipway's own backlog, in its own format
```

`src-tauri` has no tests of its own (the commands are thin) and is not a default workspace member. Replace the vendored builds from npm; do not edit them.

## Details

### Names

Project and feature folder names: `^[A-Za-z0-9][A-Za-z0-9._-]*$`, no `..`, not ending in `.lock` or `.`, and not a Windows reserved name. A feature's folder name is the worktree folder name minus `<Project>-`, and also its branch name. Before slugging a feature name, letters that do not lose their accent by Unicode decomposition are mapped (`ł` to `l`, `ß` to `ss`, `æ` to `ae`, `ø` to `o`, `đ` to `d`, `œ` to `oe`), and tabs and runs of spaces become one space. A `meta.md` without a `# ` heading gets its name from the folder name: first letter uppercased, dashes replaced by spaces.

### Instructions block

The `<!-- slipway -->` and `<!-- /slipway -->` markers count only at the start of a line; a mention elsewhere does not count. A block added before the end marker existed runs to the end of the file. **Edit description** adds the name heading to a `meta.md` without one. **Restore agent workflow settings** (`restore_workflow`) rewrites the `AGENTS.md` block and the `CLAUDE.md` import, and leaves `.claude/agents/` alone; a symlinked file has the link's target rewritten. It then commits only `AGENTS.md`, `CLAUDE.md` when it exists, and a symlink's target inside the worktree (deduplicated), leaving other staged changes out, and skips the commit when nothing changed. A path that `git status` lists before the restore (untracked included) holds the user's work: it is restored on disk but left out of the commit, and reported as `<path>: restored, not committed: it had uncommitted changes` when the restore changed it. Restore and commit errors are returned joined with `; `. `add_workflow`, used by `create_feature` and `set_feature_description`, runs the same steps with `add_instructions` and the message `Add Slipway agent instructions`.

`add_instructions` and `replace_instructions` write the block to `AGENTS.md`, then call `add_claude_import` only when `AGENTS.md` was written without error, so a failure never removes an old block from `CLAUDE.md`. `add_claude_import` never creates `CLAUDE.md`. In an existing `CLAUDE.md` it replaces a Slipway block, markers included, with `@AGENTS.md` (or only removes the block when a whole line is already `@AGENTS.md`); without a block it appends `@AGENTS.md` once, with the block's separator rules. Text outside the block is kept byte for byte. A `CLAUDE.md` whose real path is `AGENTS.md`'s is skipped.

Every write to `AGENTS.md` or `CLAUDE.md` goes through `real_path`, which follows a symlink and refuses a real path outside the worktree (`<path>: points outside the worktree, not restored`) or a broken link (`<path>: broken link, not restored`), so Slipway never writes outside the worktree through a link.

### Watching

The app watches `backlog/` in each folder of the repos folder recursively, a folder without `backlog/` yet non-recursively (to pick up a new one), and the repos folder itself for new folders; never whole worktrees, so `node_modules` or `target` churn is not watched (on macOS FSEvents still delivers it to the app, which drops it). It emits a `change` event with `{project}` about 150 ms after files settle, and the UI reloads. It also rereads the files when its window gets focus or the page reloads. Moving the repos folder in `config.json` by hand moves the watcher too.

### Terminal

The process runs in a PTY in the feature worktree (feature `""`: the project's main worktree, refused for phones) with `TERM=xterm-256color`: on macOS and Linux as `$SHELL -l -i -c '<command>'` (falling back to `/bin/sh`); on Windows as `cmd /c <command>` through ConPTY. The command is the user's own config, so unlike git it runs through a shell on purpose.

### Git

Git runs as the `git` binary without a shell. A new project folder gets `git init -b main` and a first commit `Initialize <Project>` with `backlog/meta.md`. An existing folder of the repos folder is adopted only if `.git` is a folder that git uses for it (not a parent repository), `HEAD` is on `main` (unborn is fine), no merge, cherry-pick, revert or rebase is in progress, and `git status --porcelain --untracked-files=all` is empty; Slipway then commits only `backlog/meta.md` as `Add Slipway backlog`. Anything else is refused with nothing changed (`project exists` if `backlog/meta.md` is already there; also a symlinked folder, and a `backlog/meta.md` of any kind or a `backlog` that is not a folder, checked with `symlink_metadata` so nothing is written through a link), and a failed commit removes only what the call made. A feature is refused if the folder or branch exists, the feature is already merged, or the name is empty, longer than 100 characters or not one line. Merge runs `git -C <repos>/<Project> merge --squash <feature>` and `git commit -m "<feature name>"`, then `git worktree remove <repos>/<Project>-<feature>` and `git branch -D <feature>`. Remove runs `git worktree remove --force <repos>/<Project>-<feature>` and `git branch -D <feature>`. An empty `user.name` makes the project commit fail.

An import (`import.rs`) checks the whole plan before its first write: a valid project name whose folder does not exist (`folder exists`, any kind), valid and unique feature names, feature names and descriptions as for a new feature, and phase files named `<number>-<slug>.md` with unique numbers, one-line names and a known status. It then creates the project and each feature as above and writes the phase files (left uncommitted). If a feature fails, it removes the project folder and every worktree folder the import made, never a folder that existed before, and reports `feature "<name>": <error>; nothing was imported`.

### Config and window state

`<app_config_dir>/config.json`:

```json
{"repo_dir": "...", "terminal_commands": {"<Project>": "codex"}, "last_project": "<Project>",
 "views": {"<Project>": {"feature": "<feature>", "phases": {"<feature>": "10-schema.md"}, "expanded": ["<feature>"]}},
 "devices": [{"id": "<endpoint ID>", "name": "Pixel", "paired_at": 1764000000}], "relay_url": "https://relay.example.com/",
 "keep_awake": true}
```

The Archive tab saves only the project. A feature's saved feature, phase and expanded state are cleared once it is no longer open: merged, or its worktree removed. A merged feature keeps its expanded description only until the app restarts. Closing the phase panel forgets the phase. `paired_at` is in seconds since the epoch. `keep_awake` is written only when true, and read only at start; the switch writes it. The window state is in `.window-state.json` in the same folder. The phone endpoint's key is `phone.key` (32 bytes, mode `0600` on Unix) in the same folder.

### URL routes

`#/projects/<name>/features/<name>` and `#/projects/<name>/archive/<name>`. `#/projects/<name>` selects the last open feature shown in the project (the first one if there is none), `#/projects/<name>/archive` the first merged one (the newest). `#/projects/<name>/main` shows the main worktree's terminal; it is not saved as the last feature.

### Commands

Callable from the devtools console with `window.__TAURI__.core.invoke(name, args)`. Errors reject with a string.

| Command | Args | Result |
|---|---|---|
| `get_repo_dir` | | path or `null` |
| `set_repo_dir` | `path` | saves it and watches it; error if it is not an absolute path to a folder. A broken config file is replaced |
| `list_projects` | | `[{name, description, terminal_command?, last_feature?, last?}]`; `last` is true on the last opened project |
| `set_terminal_command` | `project, command` | saves it in the config; empty removes it |
| `set_project_description` | `project, description` | writes `backlog/meta.md` in the main worktree and commits only it as `Update project description`; no commit when unchanged. Error when the main worktree is not on `main` or has a merge, cherry-pick or revert in progress; `saved, but not committed: …` when the commit fails |
| `set_last_project` | `project` | saves the project the app opens on start |
| `set_last_feature` | `project, feature` | saves the feature the project opens on |
| `set_open_phase` | `project, feature, phase` | saves the open phase's file name for the feature; null removes it |
| `set_description_expanded` | `project, feature, expanded` | saves whether the feature's description is expanded |
| `terminal_open` | `project, feature, cols, rows, onData` | starts the process unless one runs for this feature (`""`: the project's main worktree, the other terminal commands take it too), and streams its output as raw bytes (`ArrayBuffer`) to the `onData` channel, replacing an earlier channel. A UI reattaching to a running process first gets the last 256 KiB of output. The PTY takes the size of the last active viewer (the last to attach, resize or type). The exit code note comes last on the channel. Returns the process id |
| `terminal_write` | `project, feature, data` | sends input bytes (an array of numbers) to the process; makes the UI the active viewer first, resizing the PTY to its size |
| `terminal_resize` | `project, feature, cols, rows` | stores the UI's terminal size, and resizes the PTY if the UI is the last active viewer |
| `create_project` | `name, description` | path of the repo; adopts an existing clean git repo on `main`, error otherwise |
| `read_import_file` | `path` | the file's text; `file is over 1 MiB`, `not a UTF-8 text file`, or `<path>: <io error>` |
| `import_project` | `project` | path of the new project made from the resolved plan `{name, description?, features: [{name, title, description, phases?: [{file, name, description?, status}]}]}` (unknown keys are errors), with one worktree per feature and its phase files; checks everything first, and on a later failure removes only the folders it made (see Git) |
| `list_features` | `project` | open features `[{name, title, description, path, error?, phases: [{status, error}]}]`; `title` is the feature's name, `name` its folder; drops the saved feature, phases and expanded state of features no longer open (merged or removed); sorted by worktree creation time (the `commondir` mtime in `.git/worktrees/<id>/`), oldest first (undated last, ties by name) |
| `create_feature` | `project, name, title, description` | path of the new worktree, with `# <title>` in `meta.md`, the `AGENTS.md` instructions and the import in an existing `CLAUDE.md`, committed by `add_workflow` as `Add Slipway agent instructions` (only those paths, only when changed; a failure is logged); error if the folder or branch exists, the title is empty, over 100 characters or not one line, or the description is empty |
| `get_feature` | `project, feature` | open feature with `title`, `open_phase?` (the saved open phase's file), `description_expanded?` (true when its description was left expanded) and `phases: [{file, name, description, status, updated_at, error?}]` in order |
| `set_feature_description` | `project, feature, description` | rewrites the open feature's `meta.md`, keeping its title heading, and adds the `AGENTS.md` instructions and the `CLAUDE.md` import if missing, committed by `add_workflow` as for `create_feature`; error if the description is empty |
| `get_archive` | `project` | merged features with `title` and `phases` in order, without `status`, sorted by the latest commit date of `backlog/<feature>/`, newest first (undated last, ties by name) |
| `restore_workflow` | `project` | in every open feature of the project, writes the default `AGENTS.md` block and the import in an existing `CLAUDE.md`, and commits only those paths as `Restore Slipway agent workflow` (no commit when nothing changed). `{restored, errors}`: the number of features restored and `"<feature>: <error>"` for each failure (`restored, but not committed: ...` when only the commit failed); error if the project is not found |
| `merge_feature` | `project, feature` | squashes the open feature into one commit on `main` named after its title, kills its terminal, removes its worktree and deletes its branch; error with git's message, or `merged, but the worktree was not removed: ...` / `merged, but the branch was not deleted: ...`, after which the feature is in the Archive and the rest is cleaned up by hand |
| `remove_feature` | `project, feature` | discards an open feature without merging: kills its terminal, removes its worktree with `--force`, then deletes its branch with `-D`; `feature not found` for a merged or unknown feature; git's error if the worktree remove fails (the feature stays open; its terminal is stopped and files may be partly deleted), or `removed, but the branch was not deleted: ...` (the feature is gone) |
| `get_keep_awake` | | whether the app holds the keep-awake assertion (false when the OS refused it at start, even with `keep_awake` saved) |
| `set_keep_awake` | `enabled` | takes or releases the assertion (`keepawake` crate: an IOKit assertion on macOS, `SetThreadExecutionState` on Windows, a logind idle inhibitor on Linux) and saves `keep_awake`; on, an OS refusal is `keeping the system awake failed: ...` and nothing changes. Both commands are sync, so they run on the main thread: Windows ties the state to the thread that set it |
| `phone_pair` | | starts the phone endpoint if needed and opens a new pairing, replacing an open one: `{url, svg, ttl}`, the pairing URL, its QR code as SVG text and its validity in seconds |
| `list_devices` | | paired phones `[{id, name, paired_at}]` |
| `unpair_device` | `id` | removes the phone from the config and closes its connections |

Events: `change` with `{project}` after a change on disk, `terminal_exit` with `{project, feature, id, code}` when a terminal process exits (both also sent to paired phones), and `phone_paired` with `{id, name}` when a phone pairs.

A phone can call only `list_projects`, `list_features`, `get_feature`, `get_archive`, `create_feature`, `set_feature_description`, `merge_feature` and `remove_feature`, gets the `change` and `terminal_exit` events, and opens feature terminals.

### Phone app

`phone/` is the phone app: a PWA in plain ES modules over the WASM client (`phone/pkg/`), with the desktop's shared code (`web/shared.js`) and vendored libraries.

- **Install**: opened in a browser with nothing paired, it asks to install it: an **Install** button on Android, "Share, then Add to Home Screen" on iOS. **Use in this browser** skips that (desktop browsers, testing).
- **Pair**: **Scan QR** (rear camera, jsQR) or paste the `#pair=` URL, and a phone name (`iPhone` or `Android` by default). The phone's key, the desktop's address and the name are stored in IndexedDB. A pairing URL opened inside the installed app pairs right away.
- It follows the desktop's design: `phone/style.css` copies the desktop's color tokens (keep them in sync), and the icons in `phone/icons/` are rendered from `web/icon.svg` with `rsvg-convert` (the 180 px one without rounded corners: iOS rounds it).
- **Projects**, then a project's **Backlog** (with the desktop's status dot) and **Archive** features and **New feature** (name and description; the derived folder name shows under the name, desktop errors show in the form). A feature shows its description, cut at 4 lines with **Show more** / **Show less** (kept in memory only, the desktop's saved state is not used), and its phases grouped by status, each with its first 3 lines; tapping a phase shows all of it. An open feature has **Terminal** (full width, when the project has a terminal command) above one row of **Edit** (a form prefilled with the description, desktop errors in the form), **Merge** (disabled with the reason below it until the feature can be merged; a confirmation screen, git's errors in the form, then the merged feature in the archive) and **Remove** (always enabled; a confirmation screen, git's errors in the form, then the project's backlog). **Terminal** opens the feature's terminal full screen, sized to the phone, with a key row (Esc, Tab, Shift+Tab, Ctrl+C, arrows); **Back** detaches, the process keeps running.
- Terminal touch scrolling is native: `.xterm-screen` has `pointer-events: none`, so touches land on xterm's scrolling `.xterm-viewport`, and a capture listener on `.xterm-box` stops `touchstart`/`touchmove`. xterm's own touch handlers scroll in JS without momentum and do nothing while the program has mouse tracking on, which left swipes in the center stuck. `.xterm-helpers` keeps pointer events, so paste from a long press or a right-click still reaches xterm's textarea. The viewport has `overscroll-behavior: contain`, so a swipe past the end does not move the page or pull to refresh. In the alternate buffer (less, vim), which has no scrollback, the `touchmove` listener sends each move to `xterm.element` as a `WheelEvent`: xterm turns it into arrow keys, or into wheel reports when mouse tracking is on.
- Top bar (`top()` in `phone/app.js`): sticky, with a round back button (its accessible label is `Back to <parent>`) and the title, on one line with an ellipsis. The Projects page has the logo there instead: no other page shows it. The terminal's bar shows the feature's title (its folder name until the title is known).
- Splash (`#splash` in `phone/index.html`, so it shows before any script or the WASM loads; the vendor scripts are `defer`): the icon, Slipway and a status line (`Connecting to the desktop…` when paired). `hideSplash()` fades it out (150 ms, none under reduced motion) when the first connect attempt ends, the setup screen shows, or after 10 s at the latest (`api.connect()` has no timeout).
- Navigation: a new screen shows at once, with its top bar, its tabs and a skeleton of its content (`SKELETONS` in `phone/app.js`), which the desktop's data replaces; a load error replaces the skeleton with the error.
- Connection: connects on start and when the app comes to the front; "Desktop offline, retrying" while it retries (1, 2, 5, 10 s). Unpairing on the desktop, or a refused hello, clears the pairing and opens **Pair**. A protocol version mismatch asks to update Slipway or reload the app. Desktop changes reload the screen.
- A service worker caches the app shell under a version the deploy writes into `phone/sw.js`, and shows "Update available, reload" when a new deploy is waiting. It is not registered on `localhost`, so local edits show at once.
- To try it locally: `npm run build:phone`, serve the repo root (`python3 -m http.server`), open `http://localhost:8000/phone/`, **Use in this browser**, and paste the URL from the desktop's **Phone** dialog.
