---
status: done
---
# Review and security

Review the whole branch against `main` and check it for code that could harm the host machine, as described in the Slipway workflow.

## Result

- `/code-review medium` on the whole branch against `main` found nothing. No fixes, so no earlier `Done when` checks were rerun.
- Security check of `git diff main...HEAD`: no new dependencies, no install or build scripts, no network access, no new processes. The only new runtime file access is a read-only `fs::metadata` call on `<project>/.git/worktrees/<id>/commondir`. `<id>` comes from the worktree's `.git` file in the repos folder; even a crafted `..` only reads the metadata of a path next to it. Tests write only in their temp folders. No `WARNING:` lines were added to `meta.md`.
- Not checked: whether `git worktree repair` or `git worktree move` touches the `commondir` mtime on every git version.

## Review

| Reported | Fixed |
|---|---|
| No findings. | |
