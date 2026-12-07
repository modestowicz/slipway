# Incorrect content width

The description in backlog view and the description and the board in the archive view do not take the whole horizontal space that is left for them. In fullscreen mode it leaves an empty space at the right side of the app.

## Decisions

- Cause: `max-width: 900px` caps in `web/style.css` on `.feature-head .markdown` (feature description, backlog and archive), `.board-view.single` (archive board) and `.detail .form-error, .detail .description, .detail .muted` (phase details). In a window wider than about 1220px they stop short of the right edge.
- Remove all three caps, so the description, the archive board and the phase-details text fill the width of `#content`. The phase details are included, as asked by the user.
- The archive's one Done column then spans the whole main area. Keep the `single` class on `.board-view`: the UI tests use it to find the archive board.
