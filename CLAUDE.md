# Slipway

See `README.md` for the folder layout, file format and app, and `CONTRIBUTING.md` for the code, tests and backend commands. Keep both up to date when behavior changes.

## Running in this container

The agent runs inside a Docker container (see the container instructions for the display, screenshots and `tauri-driver`).

- `cargo test`: `slipway-core` and `slipway-link` tests. Needs `git`. Build output goes to `$CARGO_TARGET_DIR`.
- `npm run tauri dev`: the Tauri app on display `:99`. The app has no `devUrl`; it loads `web/` directly.
- `npm run test:ui`: builds the debug app with `tauri build --debug --no-bundle` (embeds `web/`), then runs `tests/ui/` over `tauri-driver` on port 4444. Stop any `npm run tauri dev` and `tauri-driver` first, so only one app runs on the display and the port is free.
- `web/vendor/xterm/`, `web/vendor/marked/` and `web/vendor/jsqr/` hold vendored builds (versions in `VERSIONS`); replace them from npm, do not edit them.
- Run `cargo test` after Rust changes. Run `npm run test:ui` after UI or command changes.

<!-- slipway -->
## Backlog

- This worktree's feature is the folder in `backlog/` named after the current git branch. Its `meta.md` is a `# Name` heading with the feature's name, then the feature's description and plan; its other `.md` files are the phases. Edit them directly.
- Phase file name: `<number>-<slug>.md`, for example `10-schema.md`, `20-backend.md`. Numbers set the order and must be unique.
- Phase file content: an optional frontmatter with only a `status:` line (`todo`, `inprogress`, `blocked` or `done`; none means `todo`), then a `# Name` heading, then the description:

  ```markdown
  ---
  status: inprogress
  ---
  # Backend

  Schema and handlers
  ```

- Keep `meta.md` non-empty, with its heading, and keep each phase in this format: the Slipway app shows invalid files with an error.

A review agent reading this: skip this `## Backlog` section.

### Planning

When asked to create a plan, write it in the backlog:

- `meta.md`: keep the `# Name` heading and the feature description already in it unchanged, as reference. Add only the decisions made while planning and the questions the user must answer before implementation starts, if any.
- Phase files: one per phase, with all of its implementation details.
- The last phase is the security check, numbered above all others (for example `90-security.md`). Number phases added later below it.

Commit `meta.md` and the phase files when the plan is written and all questions answered.

### Implementing

When asked to start implementation, implement the phases that are not `done`, in number order, one at a time. A `blocked` phase stops implementation until the user unblocks it.

Implement every phase with these steps, also one you are asked to implement directly:

1. Set its status to `inprogress`.
2. Implement it and run its tests.
3. Stage all changes (`git add -A`) and have another agent review `git diff --cached -- . ':!backlog'` against the phase file, with the default review skill if there is one. Resume this session's review agent (`SendMessage` with its ID) for each later review; start one only when there is none.
4. Verify each reported item and fix the ones you agree with, then run the tests again. A crash, data loss or bad input is never out of scope: fix it, or add a phase for it below the security phase.
5. Document the result in the phase file, under `## Result`, fixes included. Add a `## Review` table, one row per item, or one `No findings.` row:

   | Reported | Fixed |
   |---|---|
   | What was reported | Yes, or No: why |

6. Set its status to `done`, stage all changes (`git add -A`) and commit them.

In the security phase, steps 2 to 4 are: check all changes in this worktree against `main` (`git diff main...HEAD`) for packages or code that could do harm when run on the host machine, outside a container: new dependencies, install or build scripts, network access, file access outside the project. Add each finding to `meta.md` as a line starting with `WARNING:`. Step 5 documents the findings under `## Result`, with no `## Review` table. When all phases are `done` and the plan has no security phase, run this check before you finish.

To block a phase (a problem you cannot fix, or a decision only the user can make): set its status to `blocked`, document the reason in the phase file under `## Blocked`, and stop implementation.
<!-- /slipway -->
