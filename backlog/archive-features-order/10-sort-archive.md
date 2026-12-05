---
status: done
---
# Sort archive by last commit

Sort merged features in `get_archive` by the date of the latest commit that touched their `backlog/<feature>/` folder, newest first. See the decisions in `meta.md`.

## Steps

1. `crates/slipway-core/src/git.rs`: add `pub fn archive_dates(root: &Path) -> Result<HashMap<String, u64>, String>`. It runs the private `git` helper in the project's main worktree:
   `git -c core.quotePath=false log --format=@%ct --name-only -- backlog`
   A line starting with `@` sets the current timestamp (seconds). A file line `backlog/<feature>/<file>` maps `<feature>` to the maximum timestamp seen. Skip `backlog/meta.md` and other files directly in `backlog/`. Export it from `crates/slipway-core/src/lib.rs`.
2. Add `pub fn sort_archive(archive: &mut [Feature], dates: &HashMap<String, u64>)` next to it (or in `scan.rs`): newest date first, features without a date after them, ties by name. Export it.
3. `src-tauri/src/main.rs`, `get_archive`: take the project, then `if let Ok(dates) = archive_dates(&project.path) { sort_archive(&mut project.archive, &dates) }` before the conversion to JSON. On error keep the name order (optionally `eprintln!` the error, like `set_feature_description`). The phone uses the same function in `src-tauri/src/phone.rs`: no change there.
4. Docs:
   - `README.md`, section `### Sidebar`: the **Archive** line says merged features are listed newest first, by the latest commit to their `backlog/<feature>/` folder on `main`.
   - `CONTRIBUTING.md`: the `get_archive` row says the features are sorted by the latest commit date of `backlog/<feature>/`, newest first (undated last, ties by name). Line 156: `#/projects/<name>/archive` selects the first merged one, which is now the newest; adjust the wording if needed.
   - `scan.rs` doc comment of `Project::archive` (`by name`) stays true for `scan`; leave it.

## Tests

- `crates/slipway-core/tests/git.rs`: new test. Project with three features committed to main's `backlog/` in separate commits with distinct committer dates (set `GIT_COMMITTER_DATE` in the env of those commits, for example through a small helper or `Command` in the test), so the name order differs from the date order. Then a later commit touches only the oldest feature's file, moving it to the top. Add one untracked `backlog/<name>/meta.md` folder. Assert `archive_dates` values, and that `sort_archive` on `scan_project(...).archive` gives: newest, ..., then the untracked one. Also assert `archive_dates` on a repo with no commits returns `Err` (or an empty map) without panicking.
- Run `cargo test`.
- `tests/ui/app.test.js`, test `Merge merges into main, removes the worktree and opens the archive`: `Created/backlog/a-older/` is written to main but never committed, so it is now undated and goes after the merged `first`. Change `assert.deepEqual(await sidebarFeatures(), ['A older', 'First'])` to `['First', 'A older']`, and the comment `Merged before, and listed first: ...` to say `a-older` is an uncommitted archive folder, listed after the merged feature (newest first, undated last). This assert also covers the new order in the UI.
- Run `npm run test:ui`.

## Result

- `crates/slipway-core/src/git.rs`: `archive_dates` (one `git log` over `backlog/`, latest committer date per feature folder) and `sort_archive` (newest first, undated last, ties by name), exported from `lib.rs`.
- `src-tauri/src/main.rs`: `get_archive` sorts the archive; on a git error it logs with `eprintln!` and keeps the name order. The phone uses the same command.
- `crates/slipway-core/tests/git.rs`: new test for dates, a later commit moving a feature to the top, an uncommitted folder last, and `Err` on a repo with no commits.
- `tests/ui/app.test.js`: the Merge test and also the Remove test (same archive state, not listed in the plan) now expect `['First', 'A older']`.
- `README.md`, `CONTRIBUTING.md`: archive order documented.
- Tests: `cargo test` pass; `npm run test:ui` pass (56/56). `npm install` was run because the `tauri` CLI was missing from `node_modules`.
- Not checked by hand: the phone archive view.

## Review

No findings.
