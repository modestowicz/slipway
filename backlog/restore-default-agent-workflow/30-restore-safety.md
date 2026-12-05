---
status: done
---
# Restore safety: no writes outside the worktree, no commit of user edits

Two changes to `slipway-core`, decided after the first security check:

- Slipway never writes outside the feature's worktree through a symlink. A symlinked `CLAUDE.md`, agent file or `.claude/agents` folder whose real path is outside the worktree, or a broken link, is refused for that file with an error. Links inside the worktree (`CLAUDE.md` to `AGENTS.md`) keep working.
- Restore does not commit a path that had uncommitted changes before it ran. It still restores it on disk, commits the other paths, and reports the skipped ones.

## Files

- `crates/slipway-core/src/write.rs`
- `crates/slipway-core/src/git.rs`
- `crates/slipway-core/tests/write.rs`
- `crates/slipway-core/tests/git.rs`
- `README.md`, `CONTRIBUTING.md`

## Steps

1. `write.rs`: add a private helper `fn real_path(worktree: &Path, path: &Path) -> Result<PathBuf, String>`: the path to write for `path`, a file inside `worktree`.
   - Canonicalize `worktree` (the root).
   - If `path` is a symlink (`symlink_metadata`): `fs::canonicalize(path)`; failure (broken link) is `"<path>: broken link, not restored"`. Otherwise, if `path` does not exist: canonicalize its parent folder and join the file name. Otherwise: canonicalize `path`. This covers a symlinked parent folder, such as `.claude/agents`.
   - A result not under the root is `"<path>: points outside the worktree, not restored"` (wording from `## Copy`).
   - `<path>` in these errors is relative to the worktree, like `.claude/agents/slipway-reviewer.md`.
2. Use it at every write:
   - `add_instructions`: check `real_path` before appending, and append to its result. This also stops a broken `CLAUDE.md` link from creating its target.
   - `replace_instructions`: replace `fs::canonicalize(&path)` with `real_path`.
   - `add_agents`: after `create_dir_all`, check the folder with `real_path` on a file inside it (for example the first agent's path). An error stops it. `create_new` already refuses existing links, so files need no other check.
   - `replace_agents`: for each file, take the target from `real_path` (drop the `canonicalize` arm and the `NotFound` arm that wrote over the path). Do not stop at the first error: try every file, then return the errors joined with `"; "`. A file equal to its default is still skipped first.
   - Update the doc comments: a symlink is followed only when its real path is inside the worktree.
3. `git.rs` `restore_workflow`:
   - Build the path list (`CLAUDE.md`, the agent files, and symlink targets inside the worktree) before restoring. For a target outside the worktree, keep today's behavior: only the link path is listed.
   - Before restoring, run `git status --porcelain -z -- <paths>` and keep the set of dirty paths: any status, untracked included. A git failure here is an error before anything is written.
   - Run `replace_instructions` and `replace_agents`, keeping their errors instead of returning at the first one.
   - Commit as today (ignored filter, `git add`, `git status`, `git commit -- <paths>`), with only the paths that were not dirty. No paths left: no commit.
   - Return `Ok(())` only without any error. Otherwise return `Err` with the parts joined by `"; "`, in this order: restore errors, then one `"<path>: restored, not committed: it had uncommitted changes"` per dirty path that the restore changed, then a commit error as today (`restored, but not committed: ...`). A dirty path left unchanged by the restore is not reported.
   - Update the doc comment.
4. Tests, `tests/write.rs` (`#[cfg(unix)]` where links are used):
   - `replace_agents_refuses_a_link_outside_the_worktree`: `slipway-developer.md` links to an edited file outside the worktree; `replace_agents` returns an error naming it with `points outside the worktree`, the outside file is unchanged, and the other agent files are restored.
   - `replace_agents_refuses_a_linked_folder_outside`: `.claude/agents` links to a folder outside; no file is written there.
   - `instructions_refuse_a_link_outside_the_worktree`: `CLAUDE.md` links to a file outside; `replace_instructions` and `add_instructions` return the error and leave it unchanged.
   - `add_instructions_refuses_a_broken_link`: `CLAUDE.md` links to a missing file; error, the target is not created.
   - Keep the tests of links inside the worktree passing. Replace any test that expects a write outside the worktree, or a broken link replaced by a file, with the refusal.
5. Tests, `tests/git.rs`:
   - `restore_workflow_commits_a_symlink_target_inside_the_worktree` (from phase 10) writes outside the worktree: change it so the outside link is refused (error returned, outside file unchanged) while `CLAUDE.md` to `AGENTS.md` is still committed.
   - `restore_workflow_skips_dirty_files`: commit an edited block in `CLAUDE.md` and an edited `slipway-reviewer.md`, then add an uncommitted line outside the block in `CLAUDE.md`. After `restore_workflow`: it returns an error containing `CLAUDE.md: restored, not committed: it had uncommitted changes`; the new commit holds only `slipway-reviewer.md`; `CLAUDE.md` on disk has the default block and the user's line, and stays uncommitted.
6. Docs:
   - `README.md` Preferences and Agent instructions: links outside the feature's worktree are refused; files with uncommitted changes are restored on disk but left out of the commit, and the dialog lists them.
   - `CONTRIBUTING.md` instructions block section: `real_path`, the refusal of links outside the worktree and broken links (also for `add_instructions` and `add_agents`), and the dirty-path rule of `restore_workflow`.

The app needs no change: per-feature errors already show in the partial-failure text.

## Copy

Brief for `slipway-copywriter`, English only, in the style of the existing restore texts (phase 20, `### Texts`). They appear after `<feature>: ` in the partial-failure list, several joined with `; `:

- A file or folder link whose real path is outside the feature's worktree, so it was not restored. Starts from `<path>: points outside the worktree, not restored`.
- A broken link, not restored. Starts from `<path>: broken link, not restored`.
- A file restored on disk but left out of the commit because it had uncommitted changes before. Starts from `<path>: restored, not committed: it had uncommitted changes`.

### Texts

From `slipway-copywriter`, unchanged from the brief:

- Link outside: `<path>: points outside the worktree, not restored`
- Broken link: `<path>: broken link, not restored`
- Dirty file: `<path>: restored, not committed: it had uncommitted changes`

## Tests

`cargo test`, then `npm run test:ui` (stop any `npm run tauri dev` and `tauri-driver` first).

## Result

Done. `write.rs` has a private `real_path(worktree, path)`: it follows a symlink only when its real path is inside the worktree, and refuses a link outside (`points outside the worktree, not restored`) or a broken link (`broken link, not restored`). `add_instructions`, `replace_instructions`, `add_agents` and `replace_agents` write only through it. `add_agents` and `replace_agents` check `.claude` before `create_dir_all`, so a linked `.claude` gets nothing created outside, and `add_agents` checks `.claude/agents` itself after it, so a linked first agent file does not block the others. `replace_agents` tries every file and joins the errors with `; `. `restore_workflow` lists the dirty paths with one `git status --porcelain=v2 -z --untracked-files=all -- <paths>` call before restoring (v2, since `git()` trims output and would break v1's leading space; a rename's old path counts as dirty), restores them on disk, leaves them out of the commit, and reports each one the restore changed as `restored, not committed: it had uncommitted changes`. Under this rule, three existing tests now commit their edits before restoring: the UI restore test (which also edits `CLAUDE.md` in Created-my-new-feature so that feature still gets a commit), `restore_workflow_without_changes_makes_no_commit` and the symlink test. New tests cover links outside for files, folders and `CLAUDE.md`, broken links, a linked `.claude`, joined errors, and dirty paths, changed or unchanged. Only modified (`1`) entries of `git status --porcelain=v2` are tested, not untracked (`?`) or renames (`2`). rustfmt is not installed here, so formatting was not checked. `cargo test` and `npm run test:ui` (56/56) pass; one earlier UI run failed once in the flaky window-size test.

## Review

| Where | What | Verdict | Why |
|---|---|---|---|
| `crates/slipway-core/src/write.rs:199` | `create_dir_all` runs before the folder check, so a linked `.claude` gets `agents` created outside the worktree | fixed | `add_agents` and `replace_agents` now run `real_path` on `.claude` before `create_dir_all`. `add_agents` still checks `agents` after it. New test `agents_refuse_a_linked_claude_folder_outside` checks that nothing is created outside. |
| `crates/slipway-core/tests/git.rs:440` | No test covers a dirty path that the restore leaves unchanged | fixed | Added `restore_workflow_does_not_report_a_dirty_file_it_left_unchanged`: it returns `Ok`, makes no commit, and the file stays modified. |
| `crates/slipway-core/tests/write.rs:151` | No test covers a broken agent link in `replace_agents` or errors joined with `; ` | fixed | Added `replace_agents_reports_every_refused_file`: one broken link plus one outside link give the exact joined error, the link target is not created, and the other files are restored. |
| `crates/slipway-core/src/git.rs:143` | One `git status` per path instead of one call | fixed | Now one `git status --porcelain=v2 -z --untracked-files=all -- <paths>` call. The path is the last field of each entry, and a rename's old path counts as dirty too. Format v2 is used because `git()` trims its output, and that would break v1's leading-space status. |
| `README.md:187` | The link sentence breaks the link between "added only once" and "To have it added again" | fixed | Moved the sentence to the end of that paragraph, after "already have it." |
