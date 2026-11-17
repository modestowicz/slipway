---
status: done
---
# Detail panel

- `web/app.js`: cards are buttons (click, Enter, Space) that open the phase in a `.phase-detail` panel next to `.board` inside `.board-view`; the open phase is kept per feature across reloads and dropped when its file goes. The panel shows name, status, file, update time, error and the full description; a chevron button closes it and focuses the card again. The hidden side is `inert`; the closed panel is emptied after its animation. Cards open like a native button (Enter on keydown, Space on keyup, not after a text selection), and a re-render keeps the focus on the chevron or the card. An invalid phase shows the Blocked status.
- `web/style.css`: both sides share one grid cell. The panel's `clip-path` grows from its column's box (`--at`, `--h`) to the full width while each column moves by `--shift` column steps, so the columns ride the panel's edges out of view (0.3 s, off with reduced motion). In the narrow one-column layout the panel just replaces the board.
- UI test: open from a card, full description, the left column out left, the right ones out right, the own column covered; the chevron brings them back.
