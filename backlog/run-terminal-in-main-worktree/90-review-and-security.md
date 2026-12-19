---
status: done
---
# Review and security

Review the whole branch against `main` with `/code-review medium`, fix real findings, rerun affected checks and the full test suite, and run the security check of `git diff main...HEAD`, as defined by the user's workflow.

## Result

- Rule text in `INSTRUCTIONS` and the repo `CLAUDE.md` now names the project's main worktree (where `.git` is a folder), whatever branch it has checked out; the `write.rs` test asserts "In the project's main worktree". Phase 10's grep check, rerun with the new text: `grep -c "In the project's main worktree" CLAUDE.md` prints `1`.
- `web/app.js`, `attachTerminal`: a failed start of the shown main terminal re-renders, so **Restart** shows.
- `README.md` **Agent instructions**: a `main` with an older block keeps it; run Restore agent workflow settings, then merge a feature. `meta.md` has the correction.
- `cargo fmt --all --check`, `cargo test`: passed.
- Full UI suite (`npm run test:ui`): 62/62 passed, covering phase 20's checks.
- Security check of `git diff main...HEAD`: no new dependencies, install or build scripts, network access, or file access outside the project. The main terminal runs the user's own command in the project folder, like feature terminals, and phones cannot open it. No warnings.

## Review

| Reported | Fixed |
|---|---|
| README and `meta.md` claim main gets the new rule with the next merge, but `add_instructions` keeps an existing block, so older projects never get it | Yes: README and `meta.md` corrected, with Restore agent workflow settings then a merge as the way to bring it to `main` |
| A failed start of the main terminal shows no **Restart** until a reload | Yes: `attachTerminal` re-renders the shown main view on a failed start |
| The rule is keyed to branch `main`; a main checkout on another branch is treated as a feature worktree | Yes: the rule names the main worktree (`.git` is a folder), whatever branch is checked out |
