---
status: done
---
# Core: fixed instructions and agent restore

Make `slipway-core` always use the default instructions and add a function that restores the agent workflow and commits it.

## Files

- `crates/slipway-core/src/write.rs`
- `crates/slipway-core/src/git.rs`
- `crates/slipway-core/src/lib.rs`
- `crates/slipway-core/tests/write.rs`
- `crates/slipway-core/tests/git.rs`

## Steps

1. `write.rs`:
   - Rename `DEFAULT_INSTRUCTIONS` to `INSTRUCTIONS`; doc comment: the backlog instructions for Claude Code, without the markers, not feature-specific.
   - Delete `check_instructions`.
   - `add_instructions(worktree)` and `replace_instructions(worktree)`: drop the `text` parameter and use `INSTRUCTIONS`. Keep all other behavior (markers, line endings, symlinks, no rewrite when equal). Update their doc comments.
   - Add `pub fn replace_agents(worktree: &Path) -> Result<(), String>`: creates `.claude/agents/` if missing, then writes each of `AGENTS`, replacing an existing file. Skip a file whose content already equals the default. Write an existing file to its `fs::canonicalize` target with `write_atomic`, so a symlink stays a link (same as `replace_instructions`); write a missing file with `write_atomic` at its path. Errors as `"<path>: <error>"`. Doc comment: restores the default agent files; other files in the folder are left alone.
   - `add_agents` stays unchanged.
2. `git.rs`:
   - `create_feature`: drop the `instructions` parameter, call `add_instructions(&worktree)`, update the doc comment.
   - Add `pub fn restore_workflow(worktree: &Path) -> Result<(), String>`: runs `replace_instructions` and `replace_agents`, then commits only the restored paths with the existing `git()` helper:
     - Paths: `CLAUDE.md` and `.claude/agents/<name>` for each of `AGENTS`, relative to the worktree. For a symlink, use its `fs::canonicalize` target relative to the canonicalized worktree, when it is inside it; a target outside the worktree is not committed (nothing to commit there), the link itself still is.
     - `git add -- <paths>`, then `git status --porcelain -- <paths>`; empty output: return `Ok(())` without a commit.
     - Else `git commit -q -m "Restore Slipway agent workflow" -- <paths>`: commits only these paths, other staged changes stay staged and out of the commit.
     - A failed commit returns `Err(format!("restored, but not committed: {e}"))`; a failed restore returns its error before any git call.
   - Doc comment: what it writes, that it commits only those paths, and that it skips the commit when nothing changed.
3. `lib.rs`: export `INSTRUCTIONS`, `replace_agents` and `restore_workflow`; drop `DEFAULT_INSTRUCTIONS` and `check_instructions`.
4. Tests, `tests/write.rs`:
   - Delete `instructions_must_be_non_empty_and_without_markers`.
   - Adapt the other instruction tests to the new signatures: expected blocks become `format!("<!-- slipway -->\n{}\n<!-- /slipway -->\n", INSTRUCTIONS.trim_end())`. Keep what each test checks (around-the-block bytes, CRLF, old block without end marker, markers only at line start, symlinks).
   - New `agents_are_replaced`: an edited `slipway-reviewer.md` and an extra `other.md` in `.claude/agents/`; after `replace_agents` every `AGENTS` file equals its default and `other.md` is unchanged.
   - New `replacing_agents_keeps_a_symlinked_file` (`#[cfg(unix)]`): `slipway-developer.md` a link to an edited file; after `replace_agents` it is still a link and the target holds the default.
5. `tests/git.rs`, new tests for `restore_workflow` on a feature from `create_feature` (commit its files first if `create_feature` leaves them uncommitted):
   - `restore_workflow_commits_only_its_files`: edit the block in `CLAUDE.md` and `slipway-reviewer.md`, stage an unrelated `other.txt` and leave another unrelated file modified. After `restore_workflow`: one new commit `Restore Slipway agent workflow` touching only `CLAUDE.md` and `slipway-reviewer.md`; `other.txt` still staged, the other file still modified; files equal the defaults.
   - `restore_workflow_without_changes_makes_no_commit`: run it twice; the second run adds no commit.
6. `tests/git.rs`: drop the last argument of every `create_feature` call. Where a test checked the `"## Rules"` text in `CLAUDE.md`, check `INSTRUCTIONS` instead.

`src-tauri` will not compile after this phase; phase 20 fixes it. Do not touch it here.

## Tests

`cargo test -p slipway-core`

## Result

Done. `INSTRUCTIONS` replaces `DEFAULT_INSTRUCTIONS`, `check_instructions` is gone, `add_instructions` / `replace_instructions` / `create_feature` lost their text parameter, and `replace_agents` and `restore_workflow` are new and exported. `restore_workflow` wraps failures of `git add` and `git status`, not only `git commit`, in "restored, but not committed: ...", and drops untracked ignored paths before any git call; with no paths left it makes no commit. In `replace_agents`, a broken symlink is replaced by a regular file. `cargo test -p slipway-core` passes. `src-tauri` does not compile until phase 20.

## Review

| Where | What | Verdict | Why |
|---|---|---|---|
| `crates/slipway-core/src/git.rs:55-60` | No test for symlink path building in `restore_workflow` | fixed | Added unix test `restore_workflow_commits_a_symlink_target_inside_the_worktree`: `CLAUDE.md` links to `AGENTS.md` inside the worktree, and the developer agent links to a file outside it. The commit holds the link, `AGENTS.md` and the agent link, but not the outside target, and the outside file now holds the default. |
| `crates/slipway-core/src/write.rs:192` | A dangling symlink is replaced by a regular file in `replace_agents` | rejected | Phase step 1 defines only the case of a missing file: write it with `write_atomic` at its path. A dangling link has no target to canonicalize. The `replace_agents` doc comment does not promise to keep links; only the comment on the existing-file branch mentions links. |
| `crates/slipway-core/src/git.rs:65` | `git add` fails on gitignored paths | fixed | Untracked ignored paths are now dropped before `git add`, `git status` and `git commit`. With no paths left, the function returns `Ok` and makes no commit. Added test `restore_workflow_skips_ignored_agents`. |
| `crates/slipway-core/src/git.rs:65,69` | The user's own edits in `CLAUDE.md` outside the block go into the commit | rejected | Phase step 2 says to commit the path `CLAUDE.md` (and its link target), and the reviewer notes the phase allows this. Committing only part of the file is out of scope. |
