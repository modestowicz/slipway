# Change the order in backlog

Right now, the newest features in the backlog are displayed first. This order should be reversed.

## Decisions

- New order: oldest worktree first, by the same creation time as before (the `commondir` mtime in `<project>/.git/worktrees/<id>/`). New features show at the bottom of the Backlog.
- Features without a readable time stay last. Ties still sort by name.
- Only the Backlog changes. The Archive stays newest first.
- The sort stays in `scan` (`read_project`), so the desktop and the phone get the same order.

## User checks

- Phase 10: on the phone, the project's feature list shows the same order as the desktop.
