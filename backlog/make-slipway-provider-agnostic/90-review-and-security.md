---
status: done
---
# Review and security

Review the branch against `main`, fix the real findings, and check the diff for code that could harm the host. See the workflow's review and security steps.

## Result

- `crates/slipway-core/src/git.rs`: the body of `restore_workflow` is now `commit_instructions(worktree, apply, message)`. `restore_workflow` runs it with `replace_instructions`. The new public `add_workflow` runs it with `add_instructions` and the message `Add Slipway agent instructions`. `create_feature` and `set_feature_description` (`src-tauri/src/main.rs`) call `add_workflow`, so the instruction files they change are committed, only those paths and only when they changed. A file with uncommitted changes is still left out. `meta.md` stays for the agent to commit.
- `crates/slipway-core/src/write.rs`: `add_instructions` and `replace_instructions` call `add_claude_import` only after `AGENTS.md` was written without error, and `both` is gone. `has_import` matches the import as a whole line (LF, CRLF or end of file) in both places.
- Tests: `create_feature_commits_the_move_of_an_old_block`, `add_workflow_commits_only_clean_instruction_files`, `only_a_whole_import_line_counts`, the `AGENTS.md` failure case in `instructions_refuse_a_link_outside_the_worktree`, and the commit asserts in `creates_a_project_and_a_feature`. `restore_workflow_skips_an_ignored_agents_md` now untracks the `AGENTS.md` that `create_feature` commits.
- Docs: README "Slipway only writes to git" (New feature, Edit description) and CONTRIBUTING (the instructions block section, `add_workflow`, and the `create_feature` and `set_feature_description` rows).

Checks:
- `cargo fmt --all` and `cargo test`: passed.
- `cargo build -p slipway-app`: passed.
- Phase 30's grep checks, rerun after the doc changes: passed.
- `npm run test:ui` (full suite): 62/62 passed on the second run. The first run had 61/62: `the project form creates a git repo and opens the project` failed at the `project-select` value check (`Example` instead of `Created`), a UI timing check this change does not touch. It passed on the rerun.
- Security check of `git diff main...HEAD`: no new dependencies, build or install scripts, or network access. File writes stay on `AGENTS.md` and `CLAUDE.md` inside the worktree through `real_path`. The new commits on create and description save hold only those paths. No `WARNING:`.

## Review

| Reported | Fixed |
|---|---|
| `create_feature` and a description save leave `CLAUDE.md` modified and `AGENTS.md` untracked, so Merge is refused | Yes: both commit the instruction files they changed (`add_workflow`). Before this branch, `create_feature` already left a new `CLAUDE.md` uncommitted when `main` had no block. |
| A failed `AGENTS.md` write still removes the old block from `CLAUDE.md`, so Claude gets no instructions | Yes: `add_claude_import` runs only after the `AGENTS.md` write succeeds |
| `@AGENTS.md.bak` or `@AGENTS.mdx` counts as the import | Yes: `has_import` matches whole lines |
| Restore counts a feature as restored but commits nothing when the migration left dirty files | No: with the first fix, create and description save commit the migration, so it never leaves them dirty. A dirty file the restore leaves unchanged is the user's own work, and is deliberately not reported (`restore_workflow_does_not_report_a_dirty_file_it_left_unchanged`). |
