# Add existing folders as project

Currently user cannot add existing folder as project. Also, when folder is added, it seems that the backlog folder with meta.md file is not commited. User should be able to add existing folder as project - then the backlog folder should be created and commited. If the folder user is adding does not exist, the backlog folder should also be added and commited.

## Decisions

- **Description check**: both problems are real. `create_project` refuses any existing folder (`folder exists`), and the first commit is `--allow-empty`, so `backlog/meta.md` stays untracked (on purpose until now: `tests/git.rs` expects `?? backlog/`). A clone of the project has no project file.
- **Same form**: the New project form stays as it is. A name that matches an existing folder in the repos folder adopts that folder instead of failing. Only folders directly in the repos folder, since Slipway scans only there. The form gets a one-line hint about it.
- **New folder**: as now, but the first commit holds `backlog/meta.md` (`Initialize <Project>`), not an empty commit.
- **Existing folder**: only a clean git repo is adopted: `.git` is a directory, `HEAD` is on `main` (an unborn `main` is fine), and `git status --porcelain` is empty (no staged, unstaged or untracked changes; ignored files are fine). Slipway never commits the user's files, so no secrets or build output go in by mistake, and it never runs `git init` in an existing folder. Slipway writes `backlog/meta.md` and commits it as `Add Slipway backlog`.
- **Refused**, with nothing changed: an existing project (`project exists`), a folder that is not a git repo (the error says to run `git init -b main` and commit first), a `.git` file (worktree or submodule), a path that is not a folder, a repo on another branch or with a detached `HEAD`, a repo with uncommitted or untracked changes (this includes an untracked `backlog/meta.md`).
- **Rollback**: a failure removes only what the call made: the new folder; or in an existing repo the index entry for `backlog/meta.md`, the file, and `backlog/` if it was new.
- **Old projects** with an untracked `backlog/meta.md` are left alone (still refused as `project exists`).
- The phone cannot create projects, so it is unchanged.

WARNING: New project now runs `git rev-parse`, `git status` and `git commit` inside an existing folder that Slipway did not create. Git runs that repository's own hooks (`pre-commit`, `commit-msg`, ...) and config commands (for example `core.fsmonitor` on `git status`) on the host, so adopting a folder cloned from an untrusted source runs its code. Same exposure as running git there by hand; no new dependencies, build scripts or network access in this branch.
