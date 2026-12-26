---
status: done
---
# Review and security

Review the whole branch against `main`, fix the real findings, and check the diff for code that could harm the host machine.

## Result

Fixes: `set_project_description` refuses a `backlog` or `backlog/meta.md` that is a symlink or not a plain folder/file, and uses `git status --ignored`, so an ignored `meta.md` returns `saved, but not committed: …` instead of a silent success. **Save** in Preferences reloads the app when a save may have changed something and a later step failed. New core tests: `refuses_to_set_the_description_through_a_symlink`, `reports_an_ignored_description`.

- Phase 10 checks rerun: `cargo fmt --all` leaves no changes, `cargo test` passes; `src-tauri/src/phone.rs` still has no `set_project_description`.
- Phase 20 checks rerun: `npm run test:web` passed (5). Full suite `npm run test:ui` passed (64, 0 failed), including the new Preferences test.
- Security: `git diff main...HEAD` adds no dependencies, install or build scripts, or network access. The only file write is `backlog/meta.md` in a project's main worktree inside the repos folder, now refused through symlinks. No warnings.

## Review

| Reported | Fixed |
|---|---|
| Save writes through a symlinked `backlog` folder, outside the project | Yes: refused before writing |
| A symlinked `backlog/meta.md` is replaced by a plain file and committed | Yes: refused before writing |
| Description save fails after the command saved: the app is not reloaded | Yes: reloads in the catch when something was saved |
| `saved, but not committed`: the file changed but the app is not reloaded | Yes: same reload |
| An ignored `meta.md` is written and reported as success, without a commit | Yes: `status --ignored`, so `git add` reports the error |
