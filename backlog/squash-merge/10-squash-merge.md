---
status: done
---
# Squash merge

Replace the merge in `slipway-core` with a squash and a commit named after the feature, and update the tests and README.

- `crates/slipway-core/src/git.rs` `merge_feature`:
  - Keep every check as it is. `f.title` is the commit message.
  - Replace the last step with:
    ```rust
    git(&root, &["merge", "-q", "--squash", name])
        .and_then(|_| git(&root, &["commit", "-q", "-m", &f.title]))
        .map(drop)
        .inspect_err(|_| {
            let _ = git(&root, &["reset", "-q", "--merge"]);
        })
    ```
  - Doc comment: `git merge --squash <name>` and `git commit -m <title>`; a failed squash or commit is reset, so main stays on its old commit.
  - The comment "The aborts below must not throw away a merge the user has in progress" still holds for the reset: keep it, say "reset".
- `crates/slipway-core/tests/git.rs`:
  - `merges_and_removes_a_feature`: give `done_feature` a second commit, then check that main's `HEAD` subject is `T` (the title passed to `create_feature`), `HEAD^` is main's old commit (one parent: `git rev-list --parents -n1 HEAD` has two hashes), and the feature's files are in main.
  - `a_conflict_leaves_main_clean_on_its_old_commit`: keep it; add a file only the feature has, and check it is not left in main (`git status --porcelain` with untracked files is empty) after the failed squash.
  - New: a commit that fails leaves main clean. Make the commit fail with a `pre-commit` hook in the main repo that exits 1 (`Example/.git/hooks/pre-commit`, executable; Unix only, `#[cfg(unix)]`). Check the error, main's `HEAD` unchanged, clean status, the worktree still there.
- `tests/ui/app.test.js` "Merge merges into main...": commit in the worktree with a message other than the title (`Work`), and check main's subject is `First` and `git log -1 --format=%P` has one parent.
- `README.md`: the Merge step in "Creating and merging" (`merge --squash`, `commit -m "<feature name>"`, `git reset --merge` on failure, branch kept but needs `git branch -D`), the **Merge** sentence in "Desktop app" (one squashed commit named after the feature), the `merge_feature` command row.
- Run `cargo test` and `npm run test:ui`.

## Result

- `git.rs` `merge_feature`: `git merge -q --squash <name>`, then `git commit -q -m <title>`; if either fails, `git reset -q --merge`. The checks before it are unchanged.
- `tests/git.rs`: the merge test checks the commit subject is the title, its only parent is main's old commit and the feature's code is in main. The conflict test checks a file only the feature added is gone after the reset. New Unix-only test: a `pre-commit` hook that exits 1 leaves main on its old commit, clean, with the worktree kept.
- `tests/ui/app.test.js`: the worktree commit is now `Work`; main's subject must be `First` with one parent.
- README: the Merge step, the **Merge** button sentence and the `merge_feature` row describe the squash, the reset and `git branch -D` for the kept branch.
- After the review: `--ff` on the squash, `--cleanup=verbatim` on the commit, and Merge refuses a cherry-pick or revert in progress (tests for `merge.ff=false` and a cherry-pick).
- `cargo test` passes; `npm run test:ui` passes (38 tests).

## Review

| Reported | Fixed |
|---|---|
| `merge.ff=false` (or `branch.main.mergeOptions=--no-ff`) makes `merge --squash` fail: `options '--squash' and '--no-ff.' cannot be used together` | Yes: `--ff` added; the merge test sets `merge.ff=false` |
| `reset --merge` throws away a cherry-pick or revert in progress in main | Yes: refused like `MERGE_HEAD`, with a cherry-pick test |
| A branch with no net changes fails with "nothing to commit" | No: Merge refuses a feature already in main's backlog, so the branch's `backlog/<feature>/` always differs from main |
| Every merge now runs commit hooks and `commit.gpgSign`; a passphrase prompt fails without a terminal | Yes: README notes signing and the passphrase failure; hooks and signing are the user's config, kept on purpose |
| `commit.cleanup=strip` strips a title starting with `#`, aborting the commit | Yes: `--cleanup=verbatim` |
| UI test one-parent check passes on an empty `%P` | Yes: compares `%P` with main's `HEAD` before the merge |
