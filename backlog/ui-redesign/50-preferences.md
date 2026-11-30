---
status: done
---
# Preferences

One Preferences modal replaces the **Repos folder** and **Instructions** buttons and the terminal command input.

## Modal

Opened by `#preferences` (sliders icon at the right end of the sidebar's top row) and by Cmd+, on macOS / Ctrl+, elsewhere (a `keydown` listener in `app.js`; ignored while another dialog is open). Uses the existing `#create` dialog element. Two tabs at the top, styled as the segmented control:

- **General**
  - Repos folder: the path (monospace, wraps) and a **Change** button (`#repo-dir`) that runs `pickRepoDir()`. Applies at once, as now.
  - Terminal command for `<Project>` (only when a project is open): the input `#terminal-command`, with a hint "Runs in the feature's worktree, for example `claude`". Saved by **Save**.
- **Instructions**: the current instructions textarea and the "Also replace them in all open features of all projects" checkbox, from `openInstructions()`.

Footer: **Cancel** and **Save**. Save writes the terminal command if it changed (`api.setTerminalCommand`), and the instructions if the text changed or the checkbox is checked (`api.setInstructions`); the partial-failure message stays as now. Errors show in the modal's `.form-error`. Read the instructions when the modal opens; if that fails, the Instructions tab shows the error and Save skips it.

`openInstructions()` becomes `openPreferences(tab = 'general')`; the old header buttons and `saveTerminalCommand()` on `change` go away, and `renderHeader()` drops the code for them. The first-run **Choose repos folder** button stays in `#main`.

## Terminal without a command

The **Terminal** switch shows on every open feature (not merged). If the project has no terminal command, the terminal view shows "No terminal command for `<Project>`." and a button **Set terminal command** that opens Preferences on General with the input focused. No process starts.

## Tests (`tests/ui/app.test.js`)

- Update the existing tests that click `#instructions`, check `#repo-dir`, or type into `#terminal-command` to open Preferences first.
- New: Ctrl+, opens Preferences; Save with a changed terminal command stores it in `config.json`; the Terminal switch on a project without a command shows the message and the button opens Preferences.

## Docs

README: replace the header buttons in "Getting started", "Terminal" and "Agent instructions" with Preferences; add a short "Preferences" section. CONTRIBUTING: nothing unless a command changes.

After this phase, compare the app on display `:99` with the mockups in both themes and list remaining differences in `## Result`.

## Result

- `web/index.html`: the terminal command field and the `.sidebar-foot` buttons (`#instructions`, `#repo-dir`) are gone; their styles too.
- `web/app.js`: `openInstructions()` became `openPreferences(tab = 'general')` in `#create`: a `.view-switch` styled tab group (`#prefs-general`, `#prefs-instructions`, `aria-pressed`), **General** with the repos folder (read again with `getRepoDir()`, so a folder that is gone still shows after a failed load) and **Change** (`#repo-dir`, updates the shown path), and `#terminal-command` with the hint when a project is open; **Instructions** as before, or the read error. Save writes only what changed; the instructions textarea stays `required`, and its `invalid` event switches to its tab so an empty text does not block Save silently. `#preferences` and Cmd+, / Ctrl+, (a window `keydown` listener, ignored while `#create` is open) open it. `renderHeader()` and `saveTerminalCommand()` lost the old controls. `pickRepoDir()` resolves to the new path.
- Terminal without a command: the switch shows on every open feature; the terminal view shows "No terminal command for `<Project>`." and **Set terminal command** (`#set-terminal-command`), which opens Preferences with the input focused. Saving a command starts the process, since the feature stays on the terminal view.
- Tests: first-run checks `#preferences`; the gone-folder test opens Preferences; the instructions test switches to the Instructions tab; new: Ctrl+, opens Preferences on General, and the Terminal switch without a command opens Preferences, whose Save stores the command in `config.json` and starts the terminal. `npm run test:ui`: 50 pass.
- README: "Getting started", "Window and sidebar", "Terminal" and "Agent instructions" point to Preferences; new "Preferences" section.
- Checked on `:99` (Linux) in both themes against `mockup-linux.png`. Remaining differences from the mockup: the worktree path is a full-width box instead of a pill with a folder icon, and shows the full path instead of `~`. The Preferences modal and the terminal view are not in the mockups. Cmd+, on macOS needs a check on a Mac (WebKitGTK only tested with Ctrl+,).

## Review

| Reported | Fixed |
|---|---|
| After **Change**, the terminal command field still saves to the old project | Yes: a changed repos folder removes the field |
| A failed folder change shows its error under the modal | Yes: it shows in the modal's `.form-error` |
| Two quick Ctrl+, presses open two forms in one dialog | Yes: a guard while Preferences reads |
| The required instructions on the hidden tab may block Save silently in WebKitGTK | Yes: tested, the `invalid` handler shows the tab; UI test added |
| After saving a command from **Set terminal command**, the terminal has no focus | Yes: focused after the reload |
| Clearing the command hides a running terminal but leaves its process running | No: same as before this phase, when an empty command hid the switch |
| Ctrl+, from the focused terminal may not reach the listener | Yes: capture phase and `stopPropagation()`; UI test added |
| `getInstructions()` and `getRepoDir()` run one after the other | Yes: `Promise.all` |
| Tab labels come from a two-way ternary | No: there are only two tabs |
