---
status: done
---
# Saved expanded state

Save which open features show their whole description, in the config next to the open phase.

## `src-tauri/src/main.rs`

- `View` gets `expanded: BTreeSet<String>` (`#[serde(default, skip_serializing_if = "BTreeSet::is_empty")]`): open feature names whose description is expanded. `View::is_empty` also checks it.
- New command `set_description_expanded(project, feature, expanded: bool)`, like `set_open_phase`: validates both names, inserts or removes the feature, removes the project's view when it is empty. Register it in `invoke_handler`.
- `get_feature` adds `"description_expanded": true` when the feature is in the set (left out otherwise).
- `forget_closed_features` also drops closed features from `expanded`, and writes the config when anything was dropped.

## `web/api.js`

- `export const setDescriptionExpanded = (project, feature, expanded) => invoke('set_description_expanded', { project, feature, expanded });`

## README

- Config example: `"views": {"<Project>": {"feature": "...", "phases": {...}, "expanded": ["<feature>"]}}`.
- Commands table: the `set_description_expanded` row; `get_feature` lists `description_expanded?`; `list_features` drops saved expanded state too.
- The "remembers its view" paragraph: an open feature also reopens with its description expanded or collapsed as it was left.

## Result

- `View.expanded` (`BTreeSet<String>`) in `src-tauri/src/main.rs`, counted in `View::is_empty`.
- `set_description_expanded(project, feature, expanded)` command, registered; `get_feature` adds `description_expanded: true`; `forget_closed_features` drops closed features from `expanded`.
- `setDescriptionExpanded` in `web/api.js`.
- README: config example, commands table, remembered view paragraph.
- `cargo test` and `npm run test:ui` pass; the UI tests for the command come with phase 20.

## Review

| Reported | Fixed |
|---|---|
| `loadedKey` does not skip `description_expanded` | No: done in phase 20 |
| Only `cargo test` ran | Yes: `npm run test:ui` passes, with phase 20's tests |
| README describes the expanded state before the UI exists | No: phase 20 is committed right after |
| `set_description_expanded` does not check the feature is open | No: same as `set_open_phase`; `list_features` drops it |
| Empty view cleanup repeated in two commands | No: two copies, not worth a helper |
| `get_feature` mutates a copy of `views` to read it | Yes |
