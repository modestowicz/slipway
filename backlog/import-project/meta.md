# Import project

Import project with features
- for the llm agent to be able to create project with features
- clear JSON file schema definition, so that llm agent knows exactly how to define project
- import project button that opens a modal with the schema definition prompt ready to be copied and open file dialog - the exact UX needs to be established here, when creating the plan
- proper error handling
## Decisions

- **What an import makes**: a new project (a new git repository in the repos folder, as **New project** makes it) with its description, and one open feature per entry (a worktree and branch, as **New feature** makes it), each with its `meta.md` and optional phase files. The agent then works in those worktrees as usual.
- **New projects only**: an import refuses a name whose folder already exists in the repos folder (`folder exists: <path>`), so a failed import can always be undone by deleting folders it made. Adding features to an existing project stays **New feature**.
- **File format**: one JSON document, described by a JSON Schema (draft 2020-12) that is part of the prompt. Unknown keys are errors, so typos are caught:

  ```json
  {
    "name": "Project folder name",
    "description": "Project description, markdown (optional)",
    "features": [
      {
        "name": "Feature name, free text, one line, at most 100 characters",
        "description": "Feature description and plan, markdown, not empty",
        "phases": [
          { "name": "Phase name, one line", "description": "markdown (optional)", "status": "todo" }
        ]
      }
    ]
  }
  ```

  `features` is required and may be empty; `phases` and `status` (default `todo`) are optional. Phases are written as `10-<slug>.md`, `20-<slug>.md`, ... in array order, slugged like feature names.
- **Slugs in the frontend**: the feature folder and phase file names come from `slugify` in `web/shared.js` (it needs Unicode NFKD, which Rust's standard library lacks, and no new dependency is added). So the frontend parses and checks the file and sends the backend a resolved plan with folder and file names; the backend checks everything again before it writes anything (trust boundary).
- **UX**: an **Import project** icon button next to **New project** (`+`) in the sidebar's project row, also an **Import project** button on the empty screen with no projects. It opens a modal:
  1. A short explanation, the prompt (instructions, schema and an example) in a read-only text box, and **Copy prompt**.
  2. **Choose file…** opens the native file dialog filtered to `.json`. The file is read and checked at once. Errors list under the button, each with its JSON path (`features[1].phases[0].status: must be one of todo, inprogress, blocked, done`), and the user can pick another file.
  3. A valid file shows a preview: the project's path and each feature's name, worktree path and phase count. **Import** creates it; **Cancel** closes.
  4. Success closes the modal and opens the project. A backend error shows in the modal.
- **Errors and rollback**: the backend checks the whole plan before the first write. If a step fails after that, it deletes the project folder and every worktree folder the import made (branches and worktree records live in the project's `.git`, so that removes them too) and reports `feature "<name>": <error>; nothing was imported`. Folders that existed before are never deleted.
- **Commits**: same as **New project** and **New feature**: `Initialize <Project>` on `main`, `Add Slipway agent instructions` in each worktree. `meta.md` and the phase files are left uncommitted for the agent, as for a new feature.
- **File reading**: a new command `read_import_file(path)` returns the text of the picked file (at most 1 MiB, UTF-8). The phone gets no import.

## User checks

- On macOS and Windows: **Choose file…** opens the native dialog showing `.json` files, and the picked file loads (phase 20).
- On macOS, Windows and Linux: **Copy prompt** puts the prompt on the clipboard; paste it into the agent's terminal or another app (phase 20).

WARNING: `read_import_file` returns the text of any file up to 1 MiB whose path the webview passes, not only the file picked in the dialog.
WARNING: a failed import runs `fs::remove_dir_all` on the project and worktree folders it created under the repos folder.
