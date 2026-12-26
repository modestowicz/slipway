---
status: done
---
# Backend

Save a project's description from the backend.

## Core

In `crates/slipway-core/src/git.rs`, add `pub fn set_project_description(repos: &Path, project: &str, description: &str) -> Result<(), String>` and export it from `lib.rs`:

1. Check `valid_name(project)` and that `<repos>/<project>` has a `.git` folder and `backlog/meta.md` (else `invalid project name: ...` / `project not found: ...`, as `project_root` does; `project_root` also checks a feature name, so check inline or split out the project half).
2. Refuse when the main worktree is not on `main` (`<root> is not on main`) or has `MERGE_HEAD`, `CHERRY_PICK_HEAD` or `REVERT_HEAD` (`<root> has a merge, cherry-pick or revert in progress`), with the same checks as `merge_feature`.
3. Write `description` as is (no heading, like `init_project`) to `backlog/meta.md` with `write_atomic`. An earlier uncommitted change to the file is overwritten.
4. If `git status --porcelain -- backlog/meta.md` is empty, stop: nothing changed, no commit.
5. `git commit -q -m "Update project description" -- backlog/meta.md`, so only that file is committed and other staged changes stay staged. A failure returns `saved, but not committed: <git error>`.

Tests in `crates/slipway-core/tests/git.rs`, using the helpers there:

- Saves and commits: `scan_project` returns the new description; `git show --name-only --format= HEAD` is `backlog/meta.md`; subject `Update project description`.
- Another staged file stays staged and out of the commit.
- Empty description is saved and committed; saving the same text again makes no new commit.
- Refused on another branch and with an unknown project; nothing written.

## Tauri

In `src-tauri/src/main.rs`, add the async command `set_project_description(app, project, description)` calling the core function with `repo_dir(&app)?`, and register it in `invoke_handler`. Do not add it to the phone's allowed commands (`src-tauri/src/phone.rs`). Add `setProjectDescription(project, description)` to `web/api.js`.

## Docs

`CONTRIBUTING.md`: a `set_project_description` row in the Commands table, after `set_terminal_command`, saying what it commits and its errors.

## Done when

- `cargo fmt --all` leaves no changes and `cargo test` passes, including the new tests above.
- `grep -n set_project_description src-tauri/src/phone.rs` finds nothing.

## Result

Hand-off: `crates/slipway-core/src/git.rs` has `set_project_description` (exported from `lib.rs`) and two helpers: `main_root` (project name and existence; `project_root` now calls it) and `check_main` (not on `main`, merge/cherry-pick/revert in progress; `merge_feature` now calls it before its uncommitted-changes check). `src-tauri/src/main.rs` registers the `set_project_description` command; `web/api.js` exports `setProjectDescription(project, description)`. Tests: `sets_the_project_description`, `refuses_to_set_the_description_off_main` in `crates/slipway-core/tests/git.rs`.

- `cargo fmt --all` leaves no changes and `cargo test` passes, including the new tests: passed. `cargo check` of `src-tauri` also passes.
- `grep -n set_project_description src-tauri/src/phone.rs` finds nothing: passed.
