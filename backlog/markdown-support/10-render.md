---
status: done
---
# Markdown rendering

- `web/vendor/marked/marked.umd.js` from npm `marked`, loaded in `web/index.html`, version in `web/vendor/marked/VERSIONS`.
- `web/app.js`: `markdown(text)` helper. Escape raw HTML (override the `html` renderer token), and give links `title` = href with a click handler that calls `preventDefault`.
- Use it in the feature head (`.feature-head p`), the detail panel (`.detail .description`) and the archive (`.archived .description`, `.phases p`).
- `web/style.css`: `.markdown` styles for headings, lists, code, pre (scroll horizontally), blockquote, tables; drop `white-space: pre-wrap` on rendered descriptions. Sized to sit in the muted description text, both themes.
- UI tests: a description with a heading, list, inline code and `<img src=x onerror=...>` renders the elements and leaves the tag as text; fix the existing `textContent` assertion.
- README: descriptions render as markdown, raw HTML shown as text, links not followed.
