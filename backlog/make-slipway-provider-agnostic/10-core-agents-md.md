---
status: done
---
# AGENTS.md and the CLAUDE.md import in slipway-core

Write the block to `AGENTS.md`, and make an existing `CLAUDE.md` import it, moving an old Slipway block out of it.

- `crates/slipway-core/src/write.rs`:
  - `read_claude_md(worktree)` becomes `read_file(worktree, name)`; the block functions use `AGENTS.md`.
  - New private `add_claude_import(worktree)`: does nothing when `CLAUDE.md` does not exist (check with `symlink_metadata`, so a broken link still reaches `real_path` and is reported). Skips when `CLAUDE.md`'s real path equals `AGENTS.md`'s (both through `real_path`, compared after `canonicalize`). Never creates the file. Then, on `CLAUDE.md`'s content:
    - With a Slipway block (`find(MARKER)`; the end is computed as in `replace_instructions`: through the end marker and its newline, or to the end of the file): factor the start/end computation out of `replace_instructions` into a small helper used by both. Replace that byte range with `@AGENTS.md\n`, or with nothing when an `@AGENTS.md` line exists outside the range. Write with `write_atomic` to `real_path`'s target, so a symlinked `CLAUDE.md` stays a link. Bytes before and after the range are kept as they are (CRLF included).
    - Without a block and with an `@AGENTS.md` line (use `find`): nothing.
    - Otherwise: append `@AGENTS.md\n` in place to `real_path`'s target (refuses broken links and targets outside the worktree), with the same separator logic as `add_instructions`: factor that `sep` computation into a small helper used by both, so line endings and non-UTF-8 bytes are kept as today.
  - `add_instructions(worktree)`: adds the block to `AGENTS.md` as before, then calls `add_claude_import`. Both are tried; their errors are joined with `; `.
  - `replace_instructions(worktree)`: replaces the block in `AGENTS.md` as before (or adds it), then `add_claude_import`, same error rule.
  - Doc comments: `CLAUDE.md` becomes `AGENTS.md`; drop "for Claude Code" on `INSTRUCTIONS`; `MARKER` comment names `AGENTS.md`.
  - `GEMINI.md` is never read or written.
- `crates/slipway-core/src/git.rs`:
  - `create_feature` doc comment: `AGENTS.md`, and the import in an existing `CLAUDE.md`.
  - `restore_workflow`: build `paths` for `AGENTS.md`, and for `CLAUDE.md` only when it exists (`symlink_metadata`), with the existing symlink-target logic (a loop over the names); dedupe, since a `CLAUDE.md` link to `AGENTS.md` yields `AGENTS.md` twice. The dirty, ignored and commit logic stays as is. Doc comment updated.
- Tests (`crates/slipway-core/tests/write.rs`, `git.rs`): existing block tests move from `CLAUDE.md` to `AGENTS.md` (the symlink tests become `AGENTS.md` -> another file inside the worktree, outside it, and broken). New tests:
  - a fresh worktree gets `AGENTS.md` with the block, and no `CLAUDE.md` or `GEMINI.md`; a second call changes nothing;
  - an existing `CLAUDE.md` with `# Rules` and no block gets `\n@AGENTS.md\n` appended once (CRLF and no-trailing-newline cases use the shared separator helper); one that already has an `@AGENTS.md` line is unchanged;
  - an existing `CLAUDE.md` `A\n\n<block>B\n` becomes `A\n\n@AGENTS.md\nB\n`; a second call changes nothing; it holds no `<!-- slipway -->` afterwards, so Claude sees the rules once (only through the import);
  - with an `@AGENTS.md` line already above the block, the block is only removed and the rest is byte for byte the same;
  - CRLF: `A\r\n\r\n<!-- slipway -->\nOld\n<!-- /slipway -->\r\nB\r\n` becomes `A\r\n\r\n@AGENTS.md\nB\r\n`; an old block without end marker is replaced to the end of the file;
  - a symlinked `CLAUDE.md` (to another file inside the worktree) holding the block has the block moved in the target and stays a link;
  - `CLAUDE.md` as a symlink to `AGENTS.md` gets no import line and stays a link;
  - `CLAUDE.md` linking outside the worktree is refused with `CLAUDE.md: points outside the worktree, not restored`, while `AGENTS.md` still gets the block;
  - an existing `GEMINI.md` is left byte for byte;
  - `restore_workflow` without `CLAUDE.md` commits only `AGENTS.md`; with an existing `CLAUDE.md` holding an old block it commits `AGENTS.md` and `CLAUDE.md` in one `Restore Slipway agent workflow` commit, and `CLAUDE.md` then holds `@AGENTS.md` and no block;
  - `create_feature` asserts `AGENTS.md` holds `INSTRUCTIONS` and no `CLAUDE.md` exists.

## Done when

- `cargo fmt --all` makes no change and `cargo test` passes, with the new tests.
- `cargo build -p slipway-app` builds.

## Result

Hand-off:
- `crates/slipway-core/src/write.rs`: the block lives in `AGENTS.md`. `add_instructions` and `replace_instructions` keep their signatures; each writes the `AGENTS.md` block (`add_block`, `replace_block`), then runs `add_claude_import`, and joins both errors with `; ` (`both`). `add_claude_import` never creates `CLAUDE.md`; for an existing one it replaces a Slipway block with `@AGENTS.md` (or only removes it when an `@AGENTS.md` line is already there), otherwise appends `@AGENTS.md` once; skipped when `CLAUDE.md` links to `AGENTS.md`. Shared helpers: `read_file`, `block_range`, `append` (separator logic), `IMPORT`. `GEMINI.md` is never touched.
- `crates/slipway-core/src/git.rs`: `restore_workflow` commits `AGENTS.md`, plus `CLAUDE.md` only when it exists, plus their link targets inside the worktree, deduped. Error texts are unchanged in form, e.g. `AGENTS.md: restored, not committed: it had uncommitted changes`, `CLAUDE.md: points outside the worktree, not restored`.
- `src-tauri/src/main.rs` `restore_workflow` doc comment still says `CLAUDE.md`: left for phase 20.
- Tests: `crates/slipway-core/tests/write.rs` and `git.rs` moved to `AGENTS.md`, with new tests for the import, the block move (LF, CRLF, no end marker, already imported), symlinks, `GEMINI.md` left alone, and `restore_workflow_moves_an_old_block_out_of_claude_md`.

Checks:
- `cargo fmt --all` makes no change (`cargo fmt --all --check` passes) and `cargo test` passes, new tests included: passed.
- `cargo build -p slipway-app` builds: passed.
