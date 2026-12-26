<p align="center">
  <img src="web/icon.svg" alt="Slipway logo" width="128" height="128">
</p>

<h1 align="center">Slipway</h1>

<p align="center">A desktop kanban board for AI coding agents working in git worktrees.</p>

<p align="center">Works with Claude Code, Codex and Antigravity.</p>

<p align="center"><a href="https://modestowicz.github.io/slipway/">Product page and downloads</a></p>

Slipway shows the plan and progress of every feature you develop with an AI coding agent such as Claude Code, Codex or Antigravity. Each feature lives in its own git worktree, and its plan is a set of markdown files: one file per implementation phase, each with a status. The agent reads and writes these files with its own file tools. Slipway watches them and shows each feature as a live board with four columns: **Todo**, **In progress**, **Blocked** and **Done**.

Slipway also creates projects and features (git repos and worktrees), runs your agent in a built-in terminal, and squash-merges a finished feature into `main`.

It runs on macOS, Windows and Linux (built with Tauri v2).

## How it works

- A **project** is a git repository: its main worktree, on branch `main`.
- A **feature** is a git worktree of that project, on its own branch.
- A **phase** is one implementation step of a feature: one markdown file with a status (`todo`, `inprogress`, `blocked` or `done`).

A typical flow:

1. Create a feature in Slipway: give it a name and a description. Slipway creates the worktree and branch, writes the description to `backlog/<feature>/meta.md`, and adds instructions for the agent to the worktree's `AGENTS.md`. An existing `CLAUDE.md` gets an `@AGENTS.md` import.
2. Open the feature's terminal and ask the agent to plan the feature. It writes the plan as phase files, and asks you the questions it needs answered.
3. Ask the agent to implement the plan, with your own workflow. Each phase moves across the board as the agent updates its status.
4. When every phase is **Done**, click **Merge**. Slipway squashes the feature into one commit on `main` and removes its worktree and branch. The feature moves to the **Archive**.

## Install

Download Slipway from the [product page](https://modestowicz.github.io/slipway/#download) or the [latest release](https://github.com/modestowicz/slipway/releases/latest):

- macOS (Apple silicon and Intel): `Slipway-macos-universal.dmg`
- Windows x64: `Slipway-windows-x64-setup.exe`
- Linux x86_64: `Slipway-linux-x86_64.AppImage` or `Slipway-linux-amd64.deb`
- Linux ARM64: `Slipway-linux-aarch64.AppImage` or `Slipway-linux-arm64.deb`

The apps are not signed. To open them the first time:

- macOS: open the app once, then choose **System Settings > Privacy & Security > Open Anyway**, or run `xattr -dr com.apple.quarantine /Applications/Slipway.app`.
- Windows: choose **More info > Run anyway** in SmartScreen.
- Linux: `chmod +x` the AppImage, or install the package with `sudo apt install ./Slipway-linux-amd64.deb` (`arm64` on ARM).

Slipway runs `git` for all repository changes, so git must be installed. It looks for `git` in `PATH`, then in `/opt/homebrew/bin`, `/usr/local/bin` and `/usr/bin` (an app started from Finder or the Dock does not get your shell's `PATH`). Your git config applies, including hooks and commit signing. Commit signing that asks for a passphrase in a terminal fails.

### Build from source

1. Install a Rust toolchain, Node.js 22 or later, and the [Tauri system dependencies](https://v2.tauri.app/start/prerequisites/) (WebKitGTK on Linux).
2. Build it:

   ```sh
   npm install          # installs the Tauri CLI
   npx tauri build      # release build and installers
   ```

To run it without installing: `npm run tauri dev`.

## Getting started

1. On the first start, click the button to choose your **repos folder**: the folder that holds all your projects and their feature worktrees. Change it later in [Preferences](#preferences).
2. Click **New project** (the `+` next to the project picker) to create a project. To add a git repository that is already in the repos folder, enter its folder name (see [Creating projects and features](#creating-projects-and-features)). Or click **Import project** (the arrow next to it) to have an agent plan the whole project with its features (see [Importing a project](#importing-a-project)).
3. Open **Preferences** and set the project's **Terminal command** to the command that starts your agent, for example `claude`, `codex` or `agy` (Antigravity).
4. Click **New feature** in the sidebar, then **Terminal** to start the agent in the new worktree.

## Using the app

### Window and sidebar

The sidebar runs the full window height. Its top row and the main area's top row are the window's title bar: drag their empty space to move the window, and double-click it to maximize. The sidebar's top row holds the Slipway logo, the **Keep awake** button (coffee cup icon, see [Keep awake](#keep-awake)), the **Phone** button (phone icon, see [Phone](#phone)) and the **Preferences** button (sliders icon). On macOS, the native window buttons are at its left end and the logo is in a row below them. On Windows and Linux, the window buttons (minimize, maximize, close) are at the right end of the main area's top row, next to the feature title and the **Backlog** / **Terminal** switch (or **Restart** in the main worktree's terminal).

Below the logo is the project picker with the **New project** button (`+`) and the **Import project** button (arrow into a tray). The sidebar and the title bar stay in place while the board scrolls.

The window reopens at its last size, position and maximized state (on Wayland, not the position).

### Preferences

Click **Preferences** in the sidebar, or press Cmd+, on macOS and Ctrl+, elsewhere. It has no tabs and shows:

- the repos folder, with **Change** to pick another one (applies at once);
- the terminal command of the open project (see [Terminal](#terminal));
- the description of the open project: its `backlog/meta.md` in the main worktree. **Save** writes it and commits only that file to `main` as `Update project description`; unchanged text makes no commit. It is refused when the main worktree is not on `main` or has a merge, cherry-pick or revert in progress;
- **Restore agent workflow settings in <Project>**, when a project is open: in every open feature of that project, it replaces the `AGENTS.md` block with Slipway's default and makes an existing `CLAUDE.md` import it (see [Agent instructions](#agent-instructions)), then commits them as `Restore Slipway agent workflow`. The commit holds only `AGENTS.md`, and `CLAUDE.md` when it exists: other changes in the worktree stay as they were. A file that had uncommitted changes is restored on disk but left out of the commit, and the dialog lists it. A symlinked file whose real path is outside the feature's worktree, or a broken link, is not restored, and the dialog lists it. A feature with nothing to change gets no commit. Merged features and the project's main worktree are left alone. The dialog stays open and shows how many features were restored, or which ones failed and why.

**Save** stores the terminal command and the description; **Cancel** drops their changes. Changing the repos folder removes the terminal command and description fields and the restore button, since the open project may not be in the new folder.

### Sidebar

The sidebar has two tabs:

- **Backlog**: the **Main worktree** button (see [Terminal](#terminal)), the **New feature** button and the open features, with their worktree paths, oldest first: by the time their worktree was created. A dot shows each feature's status: blocked if the feature or any phase is invalid or any phase is blocked, else in progress if any phase is, done if all are, else to do.
- **Archive**: the merged features, with their phase counts, newest first: by the latest commit to their `backlog/<feature>/` folder on `main`.

### Feature board

The selected feature shows its description and a board of its phases.

- The description shows its first 4 lines. Click **Show more** or **Show less** to expand or collapse it. An open feature keeps this choice across restarts.
- Click **Edit description** to rewrite the feature's description, **Merge** to merge a finished feature into `main`, and **Remove** to discard a feature.
- Cards show the phase name and the first 3 lines of its description. Cards are read-only: the agent edits the phase files.
- Click a card to open the phase details: name, status, file, last change, error and the whole description. Click the chevron at the top left to close them.
- Descriptions render as markdown. Single newlines are kept as line breaks. Raw HTML and images show as text, and links do not open (hover to see the URL).
- A merged feature is read-only: one **Done** column holds all its phases in order.

The board updates live as the files change on disk. Slipway also rereads the files when its window gets focus.

Slipway remembers where you were: it opens on the last project, each project opens on its last feature, and each feature reopens the phase details that were open.

### Creating projects and features

**New project** and **New feature** open a form with a name and a description.

- A project name is its folder name. It must match `^[A-Za-z0-9][A-Za-z0-9._-]*$`, must not contain `..`, must not end in `.lock` or `.`, and must not be a Windows reserved name.
- If no folder of that name exists in the repos folder, Slipway creates a new git repository. If one exists, Slipway adds it as a project, but only if it is a git repository on branch `main` with a clean status: no staged, unstaged or untracked changes (ignored files are fine), and no merge, cherry-pick, revert or rebase in progress. An existing `backlog/` folder is kept, and each folder in it shows as a merged feature in the Archive. Slipway never commits your files and never runs `git init` in an existing folder: for a plain folder, run `git init -b main` and make a first commit by hand. Otherwise the form shows why it refused, and nothing changes: the folder is already a project, is not a git repository, is a worktree or submodule (`.git` is a file), is a file or a symlink, already has a `backlog/meta.md` (even an untracked or symlinked one), is on another branch or a detached `HEAD`, or has uncommitted or untracked changes.
- A feature name is free text: one line of at most 100 characters. Slipway derives the folder and branch name from it: accents are dropped, the text is lowercased, and each run of other characters than `a-z0-9` becomes `-` (`Café crème!` gives `cafe-creme`). The **Worktree** field shows the resulting path as you type. A name without a Latin letter or digit is refused.

Errors, including git's messages, show in the form.

### Importing a project

**Import project** creates a new project with its features and phases from one JSON file that an agent writes. It is also on the empty screen when the repos folder has no projects.

1. The dialog shows a prompt: what the file describes, its rules, its JSON Schema and an example. Click **Copy prompt**, paste it into your agent, and describe the project.
2. Click **Choose file…** and pick the `.json` file the agent saved. Slipway checks it at once and lists every problem with its place in the file, for example `features[1].phases[0].status: must be one of todo, inprogress, blocked, done`. Fix the file, or ask the agent to, and choose it again.
3. A valid file shows a preview: the project's path, and each feature's name, phase count and worktree path. Click **Import**.

The file looks like this:

```json
{
  "name": "recipe-box",
  "description": "A small web app to save and search recipes.",
  "features": [
    {
      "name": "Recipe storage",
      "description": "Store recipes in SQLite.",
      "phases": [
        { "name": "Schema", "description": "Tables and migrations." },
        { "name": "API", "status": "todo" }
      ]
    },
    { "name": "Search", "description": "Full-text search." }
  ]
}
```

- `name` is the project's folder name, with the rules of **New project**. Import makes new projects only: a name whose folder exists is refused. To add features to an existing project, use **New feature**.
- Each feature becomes a worktree and branch as with **New feature**: its `name` follows the same rules and gives the folder name, so two names must not give the same one. Its `description` is the feature's description and plan and must not be empty.
- `phases` (optional) become `10-<slug>.md`, `20-<slug>.md`, … in order. A phase `name` is one line with a Latin letter or digit; `description` is optional; `status` is `todo` (the default), `inprogress`, `blocked` or `done`.
- Unknown keys are errors, so typos are caught.

Slipway checks the whole file again before it writes anything. If a step fails after that, it deletes the project folder and every worktree folder the import made, and shows the error; folders that existed before are never touched. The project and each feature are committed as with **New project** and **New feature**; `meta.md` and the phase files are left for the agent to commit.

### Terminal

Each project can have a terminal command, set in **Preferences** (clear the field to remove it). In an open feature, the **Terminal** button replaces the board with a terminal that runs the command in the feature's worktree. Without a command, it shows **Set terminal command**, which opens Preferences. **Backlog** switches back to the board.

- On macOS and Linux, the command runs through your login shell (`$SHELL -l -i -c '<command>'`), so your `PATH`, aliases and functions from `.zshrc` or `.bashrc` work. On Windows, it runs as `cmd /c <command>`.
- Each feature has its own process. It keeps running while you look at the board or another feature, and the terminal keeps its screen and scroll position.
- Slipway keeps the last 256 KiB of output. After a window reload, **Terminal** reattaches to the running process and replays it, so the earlier screen shows again.
- When the process exits, the terminal shows the exit code. Click **Terminal** to start a new process.
- All processes are stopped when Slipway quits.

The **Main worktree** button, above **New feature** in the sidebar's **Backlog** tab, opens a terminal in the project's own folder, on `main`: for quick checks, or talks with the agent that are not about a feature. It runs the project's terminal command, with no board and no **Backlog** / **Terminal** switch. The project has one such process, kept like a feature's while you look at features or other projects; merging or removing a feature does not touch it. When it exits, click **Restart** in the title bar to start a new one. The `AGENTS.md` block tells the agent not to follow the backlog workflow there (see [Agent instructions](#agent-instructions)). The phone does not offer it.

### Keep awake

**Keep awake** in the sidebar keeps the computer from idle sleep while Slipway runs, so agents keep working and paired phones stay connected while you are away. It is like `caffeinate -i` on macOS: it works whether or not a terminal runs, and its color and tooltip show whether it is on. The setting is saved and applies again at the next start.

- The display can still turn off and the screen can still lock.
- If `config.json` cannot be saved, turning it off shows the error and the computer stays awake until Slipway quits; the saved setting would turn it on again at the next start.
- Closing a MacBook's lid still puts it to sleep, as does a laptop on battery when the OS forces it.
- If the OS refuses a click, the switch stays off, the setting is not saved and the error shows in the error bar. If it refuses at start, the switch shows off without an error, and the setting is kept for the next start.

### Phone

**Phone** in the sidebar pairs a phone, so it can list projects and features, create features, edit their descriptions, merge or remove them and use feature terminals. Slipway runs an [iroh](https://iroh.computer) endpoint; the phone app dials it end-to-end encrypted, through a relay (n0's public relays by default).

- The dialog shows a QR code and its URL, `<phone app URL>#pair=<ticket>`. The ticket holds the desktop's endpoint ID, its relay URL and a one-time secret, valid for 10 minutes; the QR code is replaced when it expires while the dialog is open. Each open makes a new pairing and invalidates the previous one. Scan it with the phone camera, install the app, then scan again from the app.
- **Paired phones** lists each phone's name and pairing date. **Unpair** (after a confirmation) removes it and closes its connections.
- A phone can list projects, features and the archive, create features, edit a feature's description, merge a feature (with the desktop's rules: all phases **Done**, no errors), remove a feature, and open feature terminals. A phone terminal is one more viewer of the feature's process: it can start the project's terminal command and type into it, so a paired phone can run anything the terminal can.
- On the phone, a feature's description also shows its first 4 lines with **Show more** / **Show less**. The phone keeps the choice until the app reloads; it does not use or change the desktop's saved state.
- At cold start the phone app shows a splash until its first connection attempt ends; with nothing paired it goes straight to install or pairing.
- A connection attempt gives up after 15 s. While the phone cannot reach the desktop and has no data to show, it shows **Can't reach your computer** with what to check (Slipway open on the computer, the computer awake and online, the phone online), under a **Can't reach your computer. Trying again…** banner: it keeps trying on its own. A screen that already shows data keeps it under the same banner. With a protocol version mismatch it shows **Slipway needs an update** instead.
- The endpoint starts with Slipway when a phone is paired, else on the first **Phone** open. A failed start shows in the dialog and is retried on the next open.
- The endpoint's key is in `phone.key` in the app config folder; the phones know the desktop by it. A broken key file is an error in the dialog, not replaced, since a new key unpairs every phone: delete it by hand to start over.
- `relay_url` in the config sets your own `iroh-relay` instead of n0's. Finding the desktop's relay still goes through n0's address lookup (`dns.iroh.link`).

**Security**: anyone who sees the QR code within its 10 minutes can pair, and a paired phone can run commands in feature terminals, squash merge features into `main`, and remove features with their unmerged work. Unpair phones you no longer use. The relay sees only encrypted traffic.

### Merging a feature

**Merge** is enabled when the feature has phases, all of them are **Done**, and none has an error. After you confirm, Slipway:

1. Squash-merges the feature branch into `main` as one commit, named after the feature.
2. Stops the feature's terminal process.
3. Removes the feature's worktree (without `--force`).
4. Deletes the feature branch with `git branch -D <feature>` (`-D`: git does not see a squash-merged branch as merged).
5. Opens the Archive.

Slipway refuses to merge unless the main worktree is on `main`, with no uncommitted changes to tracked files and no merge in progress, and the feature worktree is on its branch, with no uncommitted or untracked changes. If the merge or commit fails, Slipway runs `git reset --merge` and shows git's error.

If the worktree remove or the branch delete fails, the feature is merged and in the Archive: Slipway opens the Archive, shows the error starting with `merged, but`, and you finish the cleanup by hand.

### Removing a feature

**Remove** discards an open feature without merging it. It is always enabled for an open feature, also one with errors or no phases; a merged feature has no Remove. After you confirm, Slipway:

1. Stops the feature's terminal process.
2. Removes the feature's worktree with `git worktree remove --force`: uncommitted and untracked changes are lost.
3. Deletes the feature branch with `git branch -D <feature>`: commits not merged into `main` are lost.
4. Opens the project's backlog.

Nothing is merged into `main`, and the feature does not go to the Archive: its `backlog/<feature>/` was only on its branch. If the worktree remove fails, the feature stays open (its terminal is stopped, and some files may be deleted) and Slipway shows git's error. If only the branch delete fails, the feature is gone and the error starts with `removed, but`.

### Agent instructions

When Slipway creates a feature, or saves its description, it adds a block of instructions to `AGENTS.md` in the feature's worktree (and creates the file if it is missing). The instructions tell the agent:

- where the feature's backlog files are, and their format;
- what the four statuses mean, and to keep each phase's status current;
- to write a phase's result under `## Result`, and the reason it is blocked under `## Blocked`, in its phase file;
- where a plan lives: decisions and open questions in `meta.md`, one phase file per phase.
- that in the project's main worktree (its own folder, whatever branch it has checked out) there is no feature: the backlog workflow does not apply there, and backlog files are left alone unless asked.

How phases are implemented, reviewed and committed is not in the block: it is up to your own instructions, such as your agent's own global instructions or skills.

Codex and Antigravity read `AGENTS.md` directly. Claude Code reads `AGENTS.md` only when the worktree has no `CLAUDE.md`, so Slipway never creates `CLAUDE.md`, and makes an existing one import `AGENTS.md`:

- a Slipway block in `CLAUDE.md`, from an older Slipway, is replaced in place by an `@AGENTS.md` line, or only removed when `CLAUDE.md` already imports `AGENTS.md`, so the agent sees the block once;
- otherwise `@AGENTS.md` is appended once;
- text outside the block is kept as it is, and a `CLAUDE.md` that links to `AGENTS.md` is left alone.

Gemini CLI reads `GEMINI.md`, which Slipway does not touch: to use it, set `context.fileName` to `["AGENTS.md", "GEMINI.md"]` in its settings.

The block runs from a `<!-- slipway -->` line to a `<!-- /slipway -->` line, and is added only once. To have it added again, delete the whole block. The block is not feature-specific: it is committed with the feature, so features created from `main` after the merge already have it. Slipway never writes the block to `main` itself: `main` gets it, with its rule for the main worktree, through a feature merge. A project whose `main` already has an older block (in `AGENTS.md`, or in `CLAUDE.md` from an older Slipway) keeps it, since new features copy it and the block is added only once: run **Restore agent workflow settings** in Preferences, then merge a feature, to bring the new block to `main`. A symlinked `AGENTS.md` or `CLAUDE.md` is followed only when its real path is inside the feature's worktree: Slipway refuses to write through a link that points outside it, or through a broken link.

To get the current default block after a Slipway update, or to undo your edits to it, use **Restore agent workflow settings** in [Preferences](#preferences).

## Folder layout

The repos folder holds every project and feature worktree side by side:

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

- A project is a folder of the repos folder whose `.git` is a directory and which has `backlog/meta.md`. Other folders are ignored. The project's name is its folder name.
- A feature is a folder named `<Project>-<feature>` whose `.git` is a file pointing into `<Project>/.git/worktrees/`. `<feature>` is also its branch name.
- A feature whose folder exists in the main worktree's `backlog/` is merged: it shows in the Archive, not on the board, even if its worktree still exists.

## File format

All files are UTF-8, with `\n` or `\r\n` line endings.

### `meta.md`

No frontmatter.

- Project: the whole file is the project's description.
- Feature: the file starts with a `# Name` heading (the feature's display name), then a blank line and the description. The description must not be empty. Without a `# ` heading on the first line, the name comes from the folder name (`old-feature` gives `Old feature`), and the whole file is the description.

### Phase files

A phase file is named `<number>-<slug>.md`, for example `10-schema.md`:

```markdown
---
status: inprogress
---
# Backend

Schema and handlers
```

- Phases are ordered by the leading number, compared as a number. Ties sort by file name.
- The name is the first `# ` heading. The description is everything after it. Without a heading, the file name is the name.
- `status` is the only frontmatter field: `todo`, `inprogress`, `blocked` or `done`. No frontmatter or no `status` means `todo`.

Invalid files are never hidden: they show with an error icon next to the title (hover for the error). An invalid phase goes in the **Blocked** column, whatever its status.

## Configuration

Slipway stores its settings in `config.json` in the app config folder (on Linux `~/.config/com.modestowicz.slipway/`): the repos folder, the terminal commands, the last view, the paired phones and **Keep awake** (`keep_awake`). The terminal command is per machine, so it is not stored in the project. Slipway reads the file on every action, so a hand edit applies at once, except `keep_awake`, which applies at the next start.

## What Slipway changes on disk

Slipway only writes to git in these cases:

- **New project**: for a new folder, `git init -b main <repos>/<Project>`, writes `backlog/meta.md`, and commits it as `Initialize <Project>`. For an existing repository, writes `backlog/meta.md` and commits only that file as `Add Slipway backlog`. If a step fails, Slipway removes only what it made: the new folder, or in an existing repository the index entry for `backlog/meta.md`, the file, and `backlog/` if it was new.
- **New feature**: `git worktree add -b <feature> <repos>/<Project>-<feature> main`, then writes `backlog/<feature>/meta.md`, the instructions in `AGENTS.md` and the import in an existing `CLAUDE.md`, and commits only `AGENTS.md` and `CLAUDE.md` as `Add Slipway agent instructions` when they changed. `meta.md` is left for the agent to commit.
- **Import project**: the same as **New project** for a new folder, then **New feature** for each feature, then writes its phase files (uncommitted). If a step fails, Slipway deletes the project folder and the worktree folders it made.
- **Edit description**: adds missing instructions or the `CLAUDE.md` import, committed the same way. A file with uncommitted changes is written but left out of the commit.
- **Restore agent workflow settings**: in each open feature of the project, rewrites `AGENTS.md`'s block and the import in an existing `CLAUDE.md`, then `git add` and `git commit -m "Restore Slipway agent workflow" -- AGENTS.md CLAUDE.md` (`CLAUDE.md` only when it exists, and a symlink's target inside the worktree), skipping the commit when nothing changed.
- **Merge**: see [Merging a feature](#merging-a-feature).
- **Remove**: see [Removing a feature](#removing-a-feature).

Slipway never deletes projects. It deletes only a merged or removed feature's worktree and branch.

## Known limits

- Nothing checks the agent's backlog edits as it makes them: invalid files show only in the app.
- Worktrees outside the repos folder, or not named `<Project>-<feature>`, are not found.
- macOS asks for folder access the first time Slipway reads a repos folder under `~/Documents`, `~/Desktop` or `~/Downloads`. A sandboxed build (Mac App Store) cannot read arbitrary folders.
- Windows 11 snap layouts do not show on hover of the maximize button. Double-clicking the title bar always maximizes, even when the macOS setting says minimize or do nothing.
- The replay after a window reload holds only the last 256 KiB of output, so terminal modes a program set before that (bracketed paste, mouse tracking, cursor keys) are lost until the program sets them again.
- A background process that keeps the terminal open delays the exit message until it ends.
- The phone always goes through a relay (a browser cannot dial IP addresses), so it needs internet on both ends, and finding the desktop depends on n0's address lookup even with `relay_url`. iOS suspends the phone app in the background, which drops the connection until it is in front again. Every call and keystroke goes through the relay, so the phone terminal lags by its round trip. Some iOS versions ask for camera permission at each launch of the installed phone app.
- **Keep awake** on Linux needs systemd-logind over the system D-Bus. Its request runs on the window's thread, so a slow bus can freeze the window until D-Bus times out, and delay the start while the setting is on. GNOME and KDE run their own automatic suspend, which may not honor logind's idle lock (unchecked).
- There is no code signing, notarization or auto-update.

## Development

See [CONTRIBUTING.md](CONTRIBUTING.md) for the project layout, tests and the backend commands.

## License

Copyright © 2026 Marcin Modestowicz. Released under the [MIT License](LICENSE).

The vendored libraries in `web/vendor/` keep their own licenses, each in its folder's `LICENSE`.
