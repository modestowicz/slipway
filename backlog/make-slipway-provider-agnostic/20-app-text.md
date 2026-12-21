---
status: done
---
# App text and UI test

Remove Claude-only wording from the app; no behavior change beyond phase 10.

- `web/app.js`: restore hint becomes `Replaces an edited AGENTS.md block with the default, imports it from an existing CLAUDE.md, and commits them in each feature`; terminal command hint gives `claude`, `codex` or `agy` as examples (check the Antigravity CLI command name in its docs before writing it; drop it if unclear).
- `web/api.js`: `restoreWorkflow` comment says `AGENTS.md`.
- `src-tauri/src/main.rs`: `restore_workflow` doc comment says `AGENTS.md`.
- `tests/ui/app.test.js`, test `Preferences restores the agent workflow in the open features of the project and commits it`: write the edited block to `AGENTS.md` in each feature; give one feature an existing `CLAUDE.md` holding `# Rules\n` and the edited block. Assert each feature's `AGENTS.md` holds the default block; the feature with `CLAUDE.md` has `# Rules\n` and `@AGENTS.md` in place of the block and its commit lists `AGENTS.md` and `CLAUDE.md`; the others have no `CLAUDE.md` and commit only `AGENTS.md`; no `GEMINI.md` anywhere; the main worktree has neither `AGENTS.md` nor `CLAUDE.md`. Any other UI test reading `CLAUDE.md` moves to `AGENTS.md`.

## Done when

- `grep -rn "CLAUDE.md\|GEMINI.md" web src-tauri/src tests/ui` lists only the `CLAUDE.md` import mentions and the no-`GEMINI.md` assertion.
- After `npx tauri build --debug --no-bundle`: `node --test --test-name-pattern "Preferences" tests/ui/app.test.js` passes.

## Result

Hand-off:
- `web/app.js`: the Restore hint names `AGENTS.md` and the `CLAUDE.md` import. The terminal hint gives `claude`, `codex` or `agy` as examples. `agy` is confirmed as the Antigravity CLI command in https://antigravity.google/docs/cli/gcli-migration/.
- `web/api.js` (`restoreWorkflow` comment) and `src-tauri/src/main.rs` (`restore_workflow` doc comment) name `AGENTS.md`.
- `tests/ui/app.test.js`, the Restore test: each feature gets the edited block in `AGENTS.md`. `Created-first` also gets a `CLAUDE.md` holding `# Rules` plus the edited block. After Restore, that file is `# Rules\n@AGENTS.md\n` and its commit lists `AGENTS.md` and `CLAUDE.md`. The other feature has no `CLAUDE.md` and commits only `AGENTS.md`. No `GEMINI.md` exists, and the main worktree has no `AGENTS.md`, `CLAUDE.md`, `GEMINI.md` or `.claude`.
- The UI tests in `app.test.js` depend on the earlier tests in the file, which create the features. A `--test-name-pattern` filter therefore fails; run the whole file.

Checks:
- `grep -rn "CLAUDE.md\|GEMINI.md" web src-tauri/src tests/ui` lists only the `CLAUDE.md` import mentions and the no-`GEMINI.md` assertions: passed.
- `npx tauri build --debug --no-bundle` builds: passed. `node --test --test-name-pattern "Preferences" tests/ui/app.test.js`: failed as written, because the filtered tests need the features that earlier tests create. Instead, `node --test tests/ui/app.test.js` ran (62 tests, 62 passed, 0 failed), Restore test included: passed.
- `cargo fmt --all` makes no change: passed. `cargo test` was not rerun, because the only Rust change is a doc comment; the debug build compiled it.
