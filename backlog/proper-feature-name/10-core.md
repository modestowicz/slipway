---
status: done
---
# Core: title in meta.md

Parse and write the feature title in `slipway-core` and expose it through the Tauri commands.

- `crates/slipway-core/src/scan.rs`:
  - `Feature`: add `pub title: String` after `name`, serialized like the other fields.
  - `pub fn title_from_name(name: &str) -> String`: dashes to spaces, first character uppercased (`old-feature` to `Old feature`).
  - `pub fn parse_meta(name: &str, text: &str) -> (String, String)`: `text` with `\r\n` already normalized. If the first line starts with `# `, title = the rest trimmed (fall back to `title_from_name` when it is empty) and description = the remaining lines trimmed. Otherwise title = `title_from_name(name)` and description = the whole text trimmed.
  - `read_feature`: set `title` from `parse_meta`; on a missing or non-UTF-8 `meta.md`, `title_from_name(name)`. `meta.md is empty` still means an empty description, also for a file with only the heading.
- `crates/slipway-core/src/write.rs` (or next to `parse_meta`): `pub fn meta_text(title: &str, description: &str) -> String` = `# {title}\n\n{description}`; one function so create and edit write the same format.
- `crates/slipway-core/src/git.rs` `create_feature(repos, project, name, title, description, instructions)`: refuse a title that is empty after trim, longer than 100 characters (`chars().count()`) or with a newline (`feature name must be one line of at most 100 characters`), before any git call. Write `meta_text(title.trim(), description)`.
- `lib.rs`: export `title_from_name`, `parse_meta`, `meta_text`.
- `src-tauri/src/main.rs`:
  - `list_features`: add `"title": f.title` to the JSON.
  - `get_feature`, `get_archive`: carry `title` through `Feature` (check `get_archive` builds its JSON from `Feature`; add it if it maps fields by hand).
  - `create_feature(project, name, title, description)`: pass `title`.
  - `set_feature_description`: get the current title from the scanned feature (`project()` then find by name; `title_from_name` if the feature is not found) and write `meta_text(title, description)`. This also adds the heading to an old `meta.md` on its first save.
- `DEFAULT_INSTRUCTIONS` in `write.rs`: "Its `meta.md` is a `# Name` heading with the feature's name, then the feature's description and plan"; "Keep `meta.md` non-empty, with its heading"; planning rule: "keep the `# Name` heading and the feature description already in it unchanged". Copy the new block text into this repo's `CLAUDE.md` block.
- Tests (`crates/slipway-core`):
  - Unit: `title_from_name` (`a`, `old-feature`, `x.y_z`), `parse_meta` (heading + description, CRLF already normalized, no heading, heading only, `#` without space is description, empty heading falls back).
  - `tests/scan.rs`: a feature with a heading gets its title and a description without the heading; `old-feature` (no heading) gets `Old feature`; `meta.md missing` still has a derived title.
  - `tests/git.rs`: `create_feature` writes `# Title\n\nDescription`; refuses an empty, 101-character and two-line title, and creates no worktree for them; a 100-character title with non-ASCII letters works.
- Run `cargo test`.

## Result

- `scan.rs`: `Feature.title`, `title_from_name`, `parse_meta`; `read_feature` takes the title from the heading, or from the folder name for a missing, non-UTF-8 or heading-less `meta.md`. A heading-only `meta.md` still reports `meta.md is empty`.
- `write.rs`: `meta_text(title, description)`; `DEFAULT_INSTRUCTIONS` mention and keep the `# Name` heading. Same text copied into this repo's `CLAUDE.md` block.
- `git.rs`: `create_feature` takes `title`, refuses an empty, over-100-character or multi-line title before any git call, and writes `meta_text`.
- `main.rs`: `list_features` returns `title`; `get_feature` and `get_archive` carry it through `Feature`; `create_feature` takes `title`; `set_feature_description` writes `meta_text` with the scanned title, so an old `meta.md` gets its heading on the first save.
- Tests: unit tests for `title_from_name` and `parse_meta`; `tests/scan.rs` checks titles of headed, heading-less, missing and archived `meta.md`; `tests/git.rs` checks the written `meta.md`, the refused titles (no worktree, no branch) and a 100-character non-ASCII title. `cargo test` passes; `src-tauri` builds.
- Stopgap until phase 20: `web/api.js` `createFeature` sends the folder name as `title`, so the app can still create features. The UI test for Edit description now expects `# first\n\nSecond plan`.
- `npm run test:ui` passes (36 tests).

## Review

| Reported | Fixed |
|---|---|
| `create_feature` command needs `title`, the UI does not send it | Yes: `web/api.js` sends the name as title until phase 20 |
| An old `meta.md` starting with an unrelated `# ` heading turns it into the title | No: the planned format; phase 30 adds headings to this repo's backlog |
| `parse_meta` does not strip a UTF-8 BOM, unlike phase files | Yes, with a unit test |
| `set_feature_description` overwrites agent edits made while the dialog is open | No: existing behavior, out of scope |
| A heading-only `meta.md` reports `meta.md is empty` | No: the phase keeps this message on purpose |
| `meta_text` writes the description untrimmed while `parse_meta` trims it | Yes: `meta_text` trims the description |
| Title validation lets tabs, U+2028 and other control characters through | Yes: refuses control characters and U+2028/U+2029, with tests |
| README not updated | No: planned in phase 20 |
| `npm run test:ui` not run | Yes: run after the stopgap, passes |
