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
