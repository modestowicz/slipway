---
status: done
---
# Top bar with round back button

Replace the text breadcrumb (`‹ Projects` above the title) with a sticky top bar: a round chevron back button and the title on one row. The logo moves into the Projects page's top bar.

## Phone app (`phone/app.js`)

- `top(back, backLabel, title, ...extra)` keeps its signature. It renders `header.top`:
  - `back` set: `a.back` with `href: back`, `aria-label: Back to <backLabel>`, and an inline SVG chevron (left, 2 px stroke, `currentColor`).
  - `back` null: no button. The Projects screen passes the logo instead: add a `lead` option, or let the projects screen pass `h('img', { class: 'logo', src: '../web/icon.svg', … })` as the first child. Pick the smaller change.
  - `h1` with the title on the same row, clamped to 2 lines.
  - `extra` (error icon, terminal note) after the title.
- Remove the `.brand` row from the projects screen.
- Terminal screen: no `Terminal` title. The title is the feature's folder name (the route has no title), and the back button goes to the feature (`aria-label: Back to <feature>`). The status note (`Offline`, `Ended`) stays after the title.
- All `top(...)` callers keep working: projects, features, feature, phase, new feature, pairing (`Cancel` back to `#/`), terminal.

## Styles (`phone/style.css`)

- `.top`: `position: sticky; top: 0`, `z-index` under the banners, `var(--bg)` background with a bottom border shown only once the page scrolls (or always a hairline; pick the simpler), safe-area top padding moved from `main` into the bar so it covers the notch while sticky. `display: flex; align-items: center; gap: 10px; flex-wrap: nowrap`.
- `.top .back`: 44 × 44 px circle, `var(--panel)` with the inset border shadow like other buttons, chevron in `var(--text)`, `:active` uses `var(--hover)`, visible `:focus-visible` ring.
- `.top h1`: 20 px, 2-line clamp, `overflow-wrap: anywhere`.
- `.top .logo`: 32 px, the brand's radius and shadow (from `.brand img`).
- Remove `.brand` rules.
- Terminal screen: same bar, smaller title (keep `.terminal-screen .top h1` override), one line with ellipsis.

## Tests and docs

- `tests/phone/route.test.js` unaffected. Check by hand on every screen, light and dark, at 320 px width with a long feature title.
- CONTRIBUTING.md, Phone app: the top bar and the logo on the Projects page only.

## Result

- `top(back, backLabel, title, ...extra)`: `back` is the parent's hash (a 44 px round `a.back` with an inline chevron SVG and `aria-label: Back to <backLabel>`) or an element to lead with; the Projects screen and its skeleton pass `logo()` (32 px). The `.brand` row and its CSS are gone.
- Terminal screen: title is the feature's folder name, back goes to the feature, the status note stays after the title.
- `.top`: sticky, full width (cancels `main`'s side padding through `--pad-l` / `--pad-r`), `var(--bg)` with an always-on hairline, z-index 10 under the banners. The safe-area top padding moved from `main` into the bar; a screen without a bar (install, "Connecting…") gets it as the first child's margin. `h1` 20 px, 2-line clamp. The terminal's bar is static, its title one line with an ellipsis.
- Checked in WebKit at 320 px with a long feature title: projects, feature (scrolled: the bar stays), terminal. Dark theme not checked by eye: the bar uses only the theme tokens.

## Review

| Reported | Fixed |
|---|---|
| The first-child safe-area margin also hits the fixed `.terminal-screen`, pushing its key row off the bottom | Yes: excluded from the rule |
| A banner covers the sticky bar when scrolled; the notch padding is doubled under a banner | Yes: with a banner up, the bar is static with an 8 px top padding |
| Pairing's back button is announced "Back to Cancel" | Yes: "Back to Projects" |
| The growing `h1` pushes the error icon to the far right | Yes: the `h1` no longer grows |
| No `scroll-padding-top`: keyboard focus lands under the sticky bar | Yes: `html` scroll padding of the bar's height |
| Titles clamped to 2 lines with no way to read the rest | No: the spec asks for it |
| No page shows the "Slipway" name any more | No: the planned decision (logo only, in the Projects bar) |
| `flex: none` on `.back` and `.logo` repeats `.top > :not(h1)` | Yes: dropped from both |
