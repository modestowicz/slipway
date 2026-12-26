---
status: done
---
# Core: import a project plan

Backend for the import: validation, writes, rollback, and the two Tauri commands.

## Changes

- New `crates/slipway-core/src/import.rs`, exported from `lib.rs`:
  - Types, `#[derive(Deserialize)]` with `#[serde(deny_unknown_fields)]` (serde derive is already a dependency):
    - `Import { name: String, #[serde(default)] description: String, features: Vec<ImportFeature> }`
    - `ImportFeature { name: String /* folder and branch */, title: String, description: String, #[serde(default)] phases: Vec<ImportPhase> }`
    - `ImportPhase { file: String, name: String, #[serde(default)] description: String, status: String }`
  - `pub fn import_project(repos: &Path, plan: &Import) -> Result<PathBuf, String>`:
    1. Check everything before writing: `valid_name(name)`; the project folder does not exist (`fs::symlink_metadata`, any kind: `folder exists: <path>`); per feature `valid_name(name)`, unique feature names, the title rule and a non-empty description (factor the title check out of `create_feature` in `git.rs` into one shared function, so both use the same rule and message); per phase `file` is `valid_name`, ends in `.md`, starts with `<digits>-`, unique in its feature; `name` is not empty and one line (same rule as titles); `Status::parse(status)` is `Some`. Prefix each error with `feature "<title>": ` (and `phase "<name>": ` for phase errors).
    2. `create_project(repos, name, description)` (it takes the new-folder path, since the folder does not exist).
    3. For each feature: note whether `<repos>/<project>-<name>` exists, then `create_feature(...)`, then write each phase file with `write_atomic` into `backlog/<name>/`, using a new `phase_text(status, name, description)` in `write.rs`: `---\nstatus: <status>\n---\n# <name>\n` plus `\n<description trimmed>\n` when the description is not empty.
    4. On a failure in step 3: `fs::remove_dir_all` every worktree folder this call made (the failing feature's too, only if it did not exist before its `create_feature`), then the project folder. Return `feature "<title>": <error>; nothing was imported`, with any cleanup error appended as `; cleanup failed: <error>`.
- `src-tauri/src/main.rs`, registered in `generate_handler!`:
  - `read_import_file(path: PathBuf) -> Result<String, String>` (async): refuses a file over 1 MiB (`fs::metadata` first: `file is over 1 MiB`), reads it as UTF-8 (`not a UTF-8 text file`), other errors as `<path>: <io error>`.
  - `import_project(project: slipway_core::Import) -> Result<PathBuf, String>` (async): `slipway_core::import_project(&repo_dir(&app)?, &project)`.
- `web/api.js`: `readImportFile(path)`, `importProject(project)`, and `pickImportFile()`: `window.__TAURI__.dialog.open({ filters: [{ name: 'JSON', extensions: ['json'] }] })`, read lazily like `pickFolder` so tests can stub it. `dialog:allow-open` is already in the capabilities.
- `CONTRIBUTING.md`: the two commands in the Commands table; the import under Git details (checks first, rollback rule); `import.rs` in the project layout line of `slipway-core`.

## Tests

`crates/slipway-core/tests/import.rs` (use the helpers in `tests/common`):

- A plan with two features, one with two phases (`done` and `todo`, one with an empty description): returns the project path; `main` has `Initialize <Project>`; both worktrees exist on their branches; each `meta.md` reads back with `parse_meta` as the title and description; each phase file parses with `parse_phase` without error, with the right name, status and description; `scan_project` lists both features.
- Refused with nothing created (the repos folder lists the same entries before and after): an existing project folder; an invalid project name; duplicate feature names; an empty feature description; a bad status; a phase file name without a number; a two-line phase name.
- Rollback: create `<repos>/<Project>-second` (a plain folder with a file) before importing features `first` and `second`: the error starts with `feature "Second":` and ends with `nothing was imported`; `<Project>` and `<Project>-first` are gone; `<Project>-second` and its file are still there.
- `write.rs` unit test: `phase_text` round-trips through `parse_phase` for an empty and a non-empty description.

## Done when

- `cargo fmt --all -- --check` and `cargo test` pass, the new tests included.
- `cargo build -p slipway-app` builds (the commands compile and are registered).

## Result

Hand-off for later phases:
- `crates/slipway-core/src/import.rs`: `Import`, `ImportFeature`, `ImportPhase` (serde, `deny_unknown_fields`) and `import_project(repos, plan)`; exported from `lib.rs`. `ImportPhase.status` has no default: the frontend must send it (`todo` when the file omits it). Phase file numbers must be unique per feature.
- `crates/slipway-core/src/write.rs`: `phase_text(status, name, description)`, exported.
- `crates/slipway-core/src/git.rs`: `check_title` (crate-private), shared by `create_feature` and the import; `phase.rs` `file_number` is now `pub(crate)`.
- Error messages the UI shows: `folder exists: <path>`, `invalid project name: <name>`, `feature "<title>": invalid feature name: ...`, `... duplicate feature name: ...`, `... a feature needs a description`, `... phase "<name>": file name is not <number>-<slug>.md: ...`, `... duplicate number: N`, `... phase name must be one line of at most 100 characters`, `... status must be one of todo, inprogress, blocked, done: <s>`, and `feature "<title>": <error>; nothing was imported` after a rollback.
- `src-tauri/src/main.rs`: commands `read_import_file(path)` and `import_project(project)`, registered.
- `web/api.js`: `pickImportFile()`, `readImportFile(path)`, `importProject(project)`.
- Tests: `crates/slipway-core/tests/import.rs` (import, refusals, rollback) and `phase_text_round_trips` in `tests/write.rs` (`write.rs` has no unit test module, so the test is there).
- `CONTRIBUTING.md`: layout line, the import paragraph under Git, both commands in the table.

Checks:
- `cargo fmt --all -- --check` and `cargo test`: passed (import tests 3/3, write round-trip included).
- `cargo build -p slipway-app`: passed.
