---
status: done
---
# Backend: view state in config

Store the last project, the last feature per project and the open phase per feature in `config.json`, and return them with the existing commands.

- `src-tauri/src/main.rs`:
  - `Config`: add `last_project: Option<String>` (skipped when `None`) and `views: BTreeMap<String, View>`, project name to its view, `#[serde(default, skip_serializing_if = "BTreeMap::is_empty")]`.
  - `#[derive(Default, Serialize, Deserialize)] struct View { feature: Option<String>, phases: BTreeMap<String, String> }`: the last focused open feature, and feature name to the open phase's file name. Skip empty fields when serializing, like `Config`.
  - `set_last_project(project)`: check with `valid_name`, store `last_project`. Called by the UI only when the value changes.
  - `set_last_feature(project, feature)`: check both with `valid_name`, store `views[project].feature`. Called by the UI only when the value changes.
  - `set_open_phase(project, feature, phase: Option<String>)`: check names (the phase as a file name: `valid_name`, it is `<number>-<slug>.md`); `Some` stores, `None` removes the feature's entry. Remove a project's `View` once it is empty.
  - `list_projects`: add `"last_feature"` to the project JSON when set, like `terminal_command`, and `"last": true` to the project named by `last_project`. A `last_project` that is no longer scanned is ignored, not removed: it may be back after the repos folder changes back.
  - `get_feature`: return JSON with `"open_phase"` added when stored (serialize `Feature` with `serde_json::to_value`, then add the field, like `get_archive` does).
  - `list_features`: after the scan, drop from `views[project]` the `feature` and `phases` entries whose feature is not among the open features; write the config only if something was dropped. Read the config with `if let Ok(..)`: a broken config must not fail the feature list. This is the clearing on merge.
  - Register the three commands.
- `web/api.js`: `setLastProject(project)`, `setLastFeature(project, feature)`, `setOpenPhase(project, feature, phase)` (`phase` null to clear).
- README `## Desktop app` commands table: the three commands, `last_feature` and `last` in `list_projects`, `open_phase` in `get_feature`, the pruning in `list_features`.
- No Rust unit tests (`src-tauri` has none); covered by the UI tests in phase 20.
- Build: `cargo build -p slipway` (or the `src-tauri` package name) must pass; `cargo test` unchanged.

## Result

- `main.rs`: `Config.last_project` and `Config.views` (`View { feature, phases }`), skipped when empty.
- Commands `set_last_project`, `set_last_feature`, `set_open_phase` (null removes; an empty `View` is removed), all checking names with `valid_name`.
- Config read-modify-writes for these go through `update_config` under a `CONFIG_LOCK` mutex, so two quick UI calls do not lose one.
- `list_projects` adds `last_feature` and `last: true`; `get_feature` returns JSON with `open_phase`. Internal callers use a new `find_feature` helper.
- `list_features` calls `forget_closed_features`: it drops the saved feature and phases of features no longer open. It writes only on a change and ignores a broken config.
- `web/api.js`: `setLastProject`, `setLastFeature`, `setOpenPhase`. README: config format and commands table.
- `set_repo_dir`, `set_terminal_command` and `set_instructions` also write under the lock (review fix).
- `cargo build -p slipway-app`, `cargo test` and `npm run test:ui` (38 tests) pass. Tests for the new behavior come in phase 20.

## Review

| Reported | Fixed |
|---|---|
| `set_terminal_command`, `set_instructions` and `set_repo_dir` write the config without the lock and can undo view writes | Yes: they go through `update_config` or take the lock |
| `set_repo_dir` replaces a broken config outside the lock | Yes: same fix |
| `list_projects` returns a `last_feature` that may no longer be open | No: phase 20 uses it only when it is among the listed features |
| A feature missing from one scan loses its saved phase for good | No: by design, the prune is what clears merges done outside the app; a briefly missing worktree is rare |
| A poisoned `CONFIG_LOCK` makes every later call panic | Yes: `config_lock()` recovers the guard |
| The prune compares cloned tuples to detect a change | Yes: simplified |
| `set_terminal_command` repeats the read-modify-write | Yes: uses `update_config` |
| `list_features` reads the config twice and takes the lock on every change event | No: the config is a small file, and the prune returns early when the project has no saved view |
| `npm run test:ui` not run after command changes | Yes: run, 38 pass |
