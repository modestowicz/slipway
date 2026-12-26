---
status: done
---
# Review and security

Review the whole branch against `main`, fix the findings, run the full test suite, and check the diff for anything that could harm the host.

## Result

Hand-off: `crates/slipway-core/src/git.rs` gained `create_new_project` (crate-private, refuses an existing folder) and `init_project`, shared with `create_project`; `import_project` uses `create_new_project`. `web/import.js` strips a leading BOM before parsing. `tests/ui/app.test.js`: the project form test now waits for the project select.

Checks:
- `cargo fmt --all` and `cargo test`: passed.
- `npm run test:web`: passed (5/5, new BOM test included).
- `npm run test:ui` (full suite): 62/63 on the first run; `the project form creates a git repo and opens the project` read the project select before it refreshed. That test predates this branch. Two reruns passed 63/63; after making the test wait for the select, 63/63 again.
- Earlier checks the fixes could change: phase 10 `cargo test` import tests and phase 20 `test:web` and import UI test, all in the runs above: passed.

## Review

| Reported | Fixed |
|---|---|
| Rollback can `remove_dir_all` a repo that `create_project` adopted when the folder appeared after `check()` | Yes: the import creates the folder with `create_new_project`, which refuses an existing folder, so the rollback only removes a folder it made |
| A file with a UTF-8 BOM is refused as invalid JSON | Yes: the BOM is stripped before `JSON.parse`; test added |
| `read_import_file` reads any path the webview passes | No: the webview already runs a shell through the terminal commands, so this adds no capability; moving the dialog to the backend would also stop the UI test from driving the import. Listed as a warning in `meta.md` |
