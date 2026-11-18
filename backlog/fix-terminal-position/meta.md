# Fix terminal position

Currently, when there is a lot of text in the terminal window and the user switches to that tab from some other feature (re-focusing terminal window), the terminal window scroll is broken. It either goes to the top of the window or stays at bottom, but does not let user scroll to the top. Pressing up or down arrow usually fixes the issue, repositioning the scroll to the bottom.

The scroll of the terminal window should be tested at least for these cases:
- focus terminal window, switch to some other feature, re-focus terminal window (no text change in the terminal window in the meantime)
- focus terminal window, switch to some other feature, re-focus terminal window (more text appeared in the terminal window in the meantime

The scroll position should either stay on the content last seen or move to the bottom - depending on what is simpler and easier to implement.

## Decisions

- Cause: `render()` detaches the terminal's element when the view switches. A detached element loses its DOM scroll position, so `.xterm-viewport` comes back with `scrollTop` 0. xterm keeps its own position (`buffer.ydisp`) and only syncs `scrollTop` to it on a buffer scroll, a resize or a dimension change. A reattach at the same size triggers none of them, so the scrollbar and the rows disagree until a key press scrolls the buffer.
- Fix: on reattach, make xterm sync its viewport to the position it already has. This keeps the content last seen when the user had scrolled up, and shows the bottom when the user was at the bottom (xterm follows new output only then). No new state in the app.
- Public xterm API only, no `_core` access: the vendored xterm stays unedited.
- One phase: the fix, its UI tests and the README line.
