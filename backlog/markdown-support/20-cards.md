---
status: done
---
# Card preview

- `web/app.js`: `renderCard` shows `markdown(phase.description)` instead of `firstLine`; drop `firstLine` if unused.
- `web/style.css`: `.card .markdown` with `display: -webkit-box; -webkit-line-clamp: 3; -webkit-box-orient: vertical; overflow: hidden`, headings and block margins shrunk to the card text size, `pre` not scrolling in the card.
- UI test: a card with a long description and inline code shows at most 3 lines and the `code` element intact.
- README: cards show the first lines of the description.
