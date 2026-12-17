---
status: done
---
# Oldest first

Reverse the open-feature sort in `crates/slipway-core/src/scan.rs` `read_project`: oldest worktree first, undated (`None`) still last, ties by name (stable sort over the name-sorted `dirs`). Sort key `(created.is_none(), created)` ascending.

- Update the doc comment of `Project::features`.
- `crates/slipway-core/tests/scan.rs`: flip the expected open-feature order in `scans_open_merged_and_invalid_features` (and the comment there), rename `sorts_open_features_newest_first` to `sorts_open_features_oldest_first` and expect `["b", "win", "c", "d", "a", "e"]`.
- `tests/ui/app.test.js`: sidebar asserts that relied on newest first (`['Broken', 'New feature']`, `['First', 'My new Feature!']`, `['First', 'A older']`) and any test that relies on the first listed feature being selected: update to the new order.
- Docs: `README.md` Sidebar **Backlog** line and `CONTRIBUTING.md` `list_features` row say oldest first.

## Done when

- `cargo fmt --all` leaves no diff and `cargo test` passes.
- `npm run test:ui` passes.
- In the app, with features `b-feature` then `a-feature` created in that order, the Backlog lists `B feature` above `A feature`; a feature created through **New feature** shows at the bottom. Check with a screenshot.
- `(user check)` On the phone, the project's feature list shows the same order as the desktop.

## Result

Hand-off: `crates/slipway-core/src/scan.rs` `read_project` now sorts open features by `(created.is_none(), created)` ascending: oldest worktree first, undated last, ties by name (stable sort). The Archive order is unchanged.

- `crates/slipway-core/tests/scan.rs`: `scans_open_merged_and_invalid_features` expects oldest first; `sorts_open_features_newest_first` renamed to `sorts_open_features_oldest_first`.
- `tests/ui/app.test.js`: the fixture sets `new-feature`'s `commondir` mtime to 1 s after the epoch with `utimesSync`, so it is older than `broken` whatever the clock resolution. The project's first feature is now `New feature`: updated the first-load test, the invalid-feature icon index, and the two fallback-hash waits (`broken` to `new-feature`). Sidebar asserts flipped to `['New feature', 'Broken']` and `['My new Feature!', 'First']`; the Archive asserts stay.
- `README.md` (Sidebar, Backlog) and `CONTRIBUTING.md` (`list_features` row): oldest first.

Done when:
- `cargo fmt --all` leaves no diff and `cargo test` passes: passed (`rustfmt` component installed first).
- `npm run test:ui`: 58/58 passed (`npm install` run first: the `tauri` CLI was missing).
- App check: passed. Debug app on a temp repos folder; worktrees `b-feature` then `a-feature` listed `B feature` above `A feature`. A feature created through **New feature** showed at the bottom.
- `(user check)` Phone order: not run.
