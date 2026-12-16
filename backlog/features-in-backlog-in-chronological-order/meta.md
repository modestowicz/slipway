# Features in backlog in chronological order

Features in Archive are displayed in chronological order, but the ones in the Backlog are still sorted alphabetically. This should be adjusted, backlog should display features in chronological order (by their creation date, so the date the worktree was created).

## Decisions

- Order: newest first, like the Archive. A feature's date is its worktree's creation time.
- Creation time: the modification time of `commondir` in the worktree's admin folder, `<project>/.git/worktrees/<id>/`. `git worktree add` writes that file once, and git never rewrites it (`gitdir`, `HEAD` and `index` change later). No git process runs, so `scan` stays git-free and cheap for the watcher.
- `<id>` is the last segment of the `gitdir:` line in the worktree's `.git` file, resolved under the project's own `.git/worktrees/`, not the absolute path in the file: the path may come from another machine, as in `worktree_project`.
- Features without a readable time go after the dated ones. Ties and undated features sort by name.
- The sort happens in `scan` (`read_project`), so `list_features` serves the new order to the desktop and the phone. The date is not shown in the UI.

## User checks

- Phase 10: on the phone, the project's feature list shows the same order as the desktop. Done in the container: passed.
