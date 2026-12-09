---
status: done
---
# Security check

Check all changes in this worktree against `main` (`git diff main...HEAD`) for packages or code that could do harm when run on the host machine: new dependencies, install or build scripts, network access, file access outside the project. Add each finding to `meta.md` as a line starting with `WARNING:`.

## Result

`git diff main...HEAD`: Rust formatting, `CONTRIBUTING.md`, `CLAUDE.md` and backlog files only. No new dependencies, install or build scripts, network access or file access outside the project. No warnings.
