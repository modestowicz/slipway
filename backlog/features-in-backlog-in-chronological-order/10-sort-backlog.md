---
status: done
---
# Sort backlog by creation date

Sort open features in `scan` by their worktree's creation time, newest first. See the decisions in `meta.md`.

## Steps

1. `crates/slipway-core/src/scan.rs`:
   - Add `fn created(root: &Path, worktree: &Path) -> Option<SystemTime>`: read the `gitdir:` line of `<worktree>/.git` (share the parsing with `worktree_project`: split it into a helper that returns the path segments, or have it return the last segment too), take its last segment `<id>`, and return `fs::metadata(root.join(".git/worktrees").join(id).join("commondir")).modified().ok()`.
   - In `read_project`, collect `(created, Feature)` pairs for the open features, then sort: `Some` before `None`, newer first, ties by `name`. Store the plain `Vec<Feature>`; `Feature` gets no new field.
   - Update the doc comment of `Project::features` (`by name`) to say newest worktree first, undated last, ties by name. `scan`'s other order (projects by name) stays.
2. Phone and web: no change. `list_features` passes the order on; check that `web/` and `phone/` do not re-sort the list (none did at planning time).
3. Docs:
   - `README.md`, section `### Sidebar`: the **Backlog** line says open features are listed newest first, by the time their worktree was created.
   - `CONTRIBUTING.md`: the `list_features` row says the features are sorted by worktree creation time, newest first (undated last, ties by name).

## Tests

- `crates/slipway-core/tests/scan.rs`, `scans_open_merged_and_invalid_features`: features are made in the order `new-feature`, `empty-meta`, `no-meta`, so the expected open-feature order becomes newest first. Update its assertions on `features` order.
- New test in `crates/slipway-core/tests/scan.rs`: three features whose name order differs from their creation order. Set each `commondir` mtime explicitly with `std::fs::File::options().write(true).open(..)?.set_modified(..)` (std, no new dependency), so the test does not depend on clock resolution. Delete one feature's `commondir` and assert it comes last; two features with equal times sort by name. Also a worktree whose `.git` file has a gitdir from another machine (see `matches_gitdir_from_another_machine`) still gets its time from the local admin folder.
- `tests/ui/app.test.js`: the existing sidebar asserts (`['First', 'My new Feature!']`, fixture `broken` after `new-feature`) already match newest first. Run them; fix any assert that relied on name order.

## Done when

- `cargo fmt --all` leaves no diff and `cargo test` passes, including the new test.
- `npm run test:ui` passes.
- In `npm run tauri dev` with a project that has features `b-feature` then `a-feature` (created in that order with `git worktree add`), the Backlog tab lists `A feature` above `B feature`, newest first; check with a screenshot. Create a third feature `c-feature` through **New feature**: it shows on top.
- `(user check)` On the phone, the project's feature list shows the same order as the desktop.

## Result

Hand-off: `crates/slipway-core/src/scan.rs` sorts `Project::features` in `read_project` by `created(root, worktree)`, the `commondir` mtime in `<project>/.git/worktrees/<id>/`. `<id>` comes from the new `gitdir_tail` helper, which `worktree_project` now also uses. `Feature` has no new field. `web/` and `phone/` do not re-sort, so they needed no change.

- `crates/slipway-core/tests/scan.rs`: the `created` helper sets `commondir` mtimes. `scans_open_merged_and_invalid_features` now expects newest first. The new test `sorts_open_features_newest_first` covers creation order that differs from name order, equal times sorted by name, a missing `commondir` sorted last, and a `.git` file from another machine.
- `crates/slipway-core/tests/write.rs`: fixed the stale `ends_with` assert in `instructions_are_added_once`. It already failed on `main` after `c68dee4` changed the instructions text, and it kept `cargo test` from passing.
- `README.md` (Sidebar, Backlog) and `CONTRIBUTING.md` (`list_features` row): order documented.

Done when:
- `cargo fmt --all` leaves no diff and `cargo test` passes: passed.
- `npm run test:ui`: 58/58 passed. `the project form creates a git repo and opens the project` failed in 2 of 3 runs, unrelated to this change. `go()` sets the hash before `load()` updates `#project-select`, so the test can read the select too early. `npm install` was run because the `tauri` CLI was missing.
- App check: passed. The debug app ran on a temp repos folder, with the same embedded `web/` as `tauri dev`. Worktrees `b-feature` then `a-feature` were listed as `A-feature`, `B-feature`. `C feature`, created through **New feature**, then showed on top.
- `(user check)` Phone order: passed, run in the container. Built the phone WASM (`npm run build:phone`) and served the repo on localhost. Paired it in Chrome from the desktop's Phone dialog, through n0's relay. The Demo project's Backlog showed `C feature`, `A-feature`, `B-feature`, the same as the desktop.
