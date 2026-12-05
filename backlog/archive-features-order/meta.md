# Archive features order

Right now archived features seem to be sorted by name. They should be sorted by the date of the latest commit introduced to their backlog/feature-name folder.

## Decisions

- Order: newest first. A feature's date is the committer date (`%ct`) of the latest commit on `main` that touched `backlog/<feature>/`. A squash merge commits at merge time, so the last merged feature is on top.
- Folders with no commit (untracked in main's `backlog/`) go after the dated ones. Ties and undated folders sort by name.
- The dates come from one `git log` over `backlog/` in the main worktree, run only by `get_archive`. `scan` stays git-free: the watcher and the open features call it often.
- If `git log` fails (git missing, no commits), `get_archive` keeps the name order and does not fail.
- `get_archive` serves both the desktop and the phone, so both get the new order. The date is not shown in the UI.
