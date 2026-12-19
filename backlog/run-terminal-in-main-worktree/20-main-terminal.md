---
status: done
---
# Main worktree terminal

A terminal in the project's main worktree, opened from the sidebar.

## Backend

- `src-tauri/src/terminal.rs`, `attach`: resolve the working folder with `""` as the main worktree:

  ```rust
  let path = if feature.is_empty() { crate::project(app, project)?.path } else { find_feature(app, project, feature)?.path };
  ```

  `project` in `main.rs` is private: make it `pub(crate)` or import it like `find_feature`. Update the module doc and `Terminals` doc: key `(project, "")` is the main worktree.
- `write`, `resize`, `detach`, `stop`, `kill_all` work on the key unchanged.
- `src-tauri/src/phone.rs`, the `terminal` handler: return `Err("unknown feature")` when `feature` is empty, before `terminal::attach`.
- `terminal_exit` events carry `feature: ""` for main: the UI handles it.

## Frontend (`web/app.js`, `web/style.css`)

- Route: `load()` regex accepts `#/projects/<p>/main`. Then `next.main = true`, `next.tab = 'board'`, features are listed for the sidebar, `next.feature = null`, hash `mainHash(project)` = `${projectHash(project)}/main`. Add `main: false` to the initial `state`. Do not call `setLastFeature` for it. A `main` hash with an unknown project falls back like other hashes (to that project's feature view, not main).
- Sidebar (`renderSidebar`), Backlog tab only: before `#new-feature`, a `ul.features` with one `li` (`selected` when `state.main`): link to `mainHash`, `icon(ICONS.terminal)` in place of the status dot, `<strong>Main worktree</strong>`, `<small>` with the main path. Compute the path like `worktreePath`: repos folder, separator, project name (add `mainPath(project)` next to `worktreePath` and share the separator logic). Align the icon with the dots in CSS.
- Main view (`renderMain`): when `state.main`, render `renderMainTerminal()` in place of `renderBoard()`:
  - main bar: `h2` `Main worktree`; when the terminal process exited, a `button#restart-terminal` **Restart** (`icon(ICONS.terminal)`) that sets `t.exited = false` and calls `render()`.
  - content: `.feature-head` with `code` path; then, without a terminal command, the same empty screen and **Set terminal command** button as `renderBoard`  (extract that screen into a small function used by both); else the terminal element from `terminalFor(project.name, '')` and `queueMicrotask(() => attachTerminal(project.name, ''))`.
  - focus the terminal when the view opens from the sidebar link (as `showTerminal(true)` does).
- `api.onTerminalExit`: after marking exited, `render()` when the exited terminal is the shown main terminal (`feature === ''`, `state.main`, same project), so **Restart** appears.
- Preferences save: the existing focus-after-save branch also focuses the main terminal when `state.main`.
- `featureKey(project, '')` = `<project>/`; no other change to the terminal map.
- No change to `renderBoard`, merge or remove: they never touch the `""` key.

## Docs

- `README.md`, **Terminal** section: describe **Main worktree** in the sidebar: a terminal in the project's main worktree, with the project's terminal command, one process per project, kept like a feature's, **Restart** after an exit; for quick checks and talks with the agent that are not about a feature; the `CLAUDE.md` block tells the agent not to follow the backlog workflow there (link to Agent instructions). **Window and sidebar** / **Sidebar**: mention the item.
- `CONTRIBUTING.md`: if it documents terminal commands or the terminal key, note that feature `""` is the main worktree.

## Tests (`tests/ui/app.test.js`)

Add after the feature terminal tests, reusing their helpers (`untilScreen`, `type`, `screen`):

- `Main worktree opens a terminal in the project folder`: click the sidebar's Main worktree link, `untilScreen('ready')`, screen includes `join(repos, 'Example')` and not `Example-new-feature`; no `.board`, no `#show-terminal`; hash ends with `/main`; the item is `selected`.
- `the main terminal keeps running across features, and Restart starts a new process after an exit`: type input, switch to a feature and back, earlier output still shows; then end the process (the test command ends with `exit 3` after `cat`: send Ctrl+D), `until` `#restart-terminal`, click it, `untilScreen('ready', 2)`.
- `a reload on the main view stays on it`: reload, `until` the Main worktree item is selected.
- `the Archive tab has no Main worktree item`.

## Done when

- `cargo fmt --all --check` and `cargo test` pass.
- The UI tests that cover this phase pass: `npx tauri build --debug --no-bundle && node --test --test-concurrency=1 --test-name-pattern='[Tt]erminal|Main worktree|Archive tab' tests/ui/app.test.js`. If the tests in the file depend on earlier ones, widen the pattern only as far as they need, not to the whole suite.
- Screenshot of the app (`npm run tauri dev`, `import -window root`) with the main view open shows the sidebar item selected, the title `Main worktree` and the terminal output; inspect it for alignment with the feature items.

## Result

Hand-off: the main worktree's terminal is feature `""`.

- `src-tauri/src/terminal.rs`: `attach` resolves `""` with `crate::project(...)?.path` (kept private; a child module reaches it). Module and `Terminals` docs name the `""` key.
- `src-tauri/src/phone.rs`: the phone `terminal` handler refuses `""` with `unknown feature`.
- `web/app.js`: `state.main`, `mainHash` (`#/projects/<p>/main`), `repoPath`/`mainPath` (shared by `worktreePath`), `renderMainTerminal`, `noTerminalCommand` (shared with `renderBoard`), `restartMainTerminal`, `#restart-terminal`. `viewKey` gives the main view its own key; `render` focuses the main terminal when the view opens. `onTerminalExit` re-renders for the shown main terminal. The Preferences command hint now says "the feature's worktree or the main worktree".
- `web/style.css`: `#main-worktree` above **New feature**. After review, at the user's request, it is a primary button like **New feature** (`aria-current=page` when shown), not a list item.
- `tests/ui/app.test.js`: 4 new tests after the feature terminal tests. Existing selectors for the feature list (`.features strong`, `.features li`, `sidebarFeatures`) now use `.features:not(.main-worktree)`.
- Docs: `README.md` (Window and sidebar, Sidebar, Terminal), `CONTRIBUTING.md` (Terminal, `terminal_open`, URL routes).

Checks:

- `cargo fmt --all --check` and `cargo test`: passed.
- UI tests: passed (13/13). The pattern was widened to `[Tt]erminal|Main worktree|Archive tab|with a repos folder|backlog and back`, since the terminal tests need the repos folder test and "a reload, then Terminal" needs "switching to the backlog and back". The tests with changed selectors also passed (`with a repos folder|invalid feature shows|Archive sidebar|unknown archived`, 4/4).
- Screenshot (debug build run directly on `:99`, temp config and repos): the Main worktree item is selected, the title is `Main worktree`, the terminal shows `pwd`, `git status` on `main` and typed input; the terminal icon lines up with the feature status dots. After `exit`, **Restart** shows in the main bar next to the window buttons.
