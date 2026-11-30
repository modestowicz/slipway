---
status: done
---
# Theme and controls

Move the approved look of colors and controls from `examples/mockup.html` into `web/style.css`, without changing the layout yet.

- `:root` tokens (light and dark) replaced by the mockup's: icon-derived accent and accent gradient, navy-tinted dark surfaces, new `--sidebar`. Keep the token names the rest of the stylesheet uses; drop the ones nothing uses anymore.
- `<meta name="theme-color">` in `web/index.html` to the new accent.
- Source of truth: the `<style>` in `examples/mockup.html` (tokens on `:root` and `.dark`; in the app, `.dark` becomes `@media (prefers-color-scheme: dark)`) and the three approved images `examples/mockup-*.png`.
- Icons: inline 16px stroke SVGs (`svg.i` in the mockup, `aria-hidden="true"`) on the Backlog / Terminal switch, **Edit description** and **Merge**, as in the mockup. Built in `app.js` with `h()`.
- Controls: `button`, `button.primary`, icon buttons, `input`, `select` (with the `--chevron` image in the new muted color), `textarea`, checkboxes (`accent-color`), `.view-switch` as a segmented control, `.sidebar-tabs` likewise, focus rings. Disabled and hover states for each.
- Dialogs (`dialog`, `.create` forms, merge dialog): new radius, padding, backdrop tint and shadow from the mockup.
- Board: columns, cards, the phase detail panel, the error icon and the markdown styles take the new radius, surfaces and borders. Phase colors unchanged.
- Terminal: xterm theme background and foreground matched to the new surfaces, if the terminal sets them in `app.js`.
- Accessibility from the mockup: `aria-current` on the selected sidebar tab, `aria-pressed` on the view switch buttons, the error icon on `#d23f31` in both themes.
- Check contrast: body and muted text on every surface at least 4.5:1, the accent on its background at least 3:1 for UI and 4.5:1 for text (light theme uses the darker accent for text if needed).

Tests: `npm run test:ui` must pass unchanged. Look at the app on display `:99` in both themes (`GTK_THEME=Adwaita:dark` or the WebKit dark setting) and compare with the mockups.

## Result

- `web/style.css`: the mockup's tokens for light and dark (`--sidebar`, `--accent-gradient` and `--backdrop` are new; `--accent-hover`, `--accent-btn` and `--accent-btn-hover` are gone). The chevron uses the new muted color. Controls are filled, 32px high, with a 1px inset shadow instead of a border; primary buttons use the gradient; `.back` is a ghost icon button (with a `button.icon` class for later phases); inputs, selects and textareas get the accent focus ring; checkboxes take `accent-color`. `.view-switch` and `.sidebar-tabs` are segmented controls. Dialogs: 16px radius, navy-tinted blurred backdrop. Columns, cards (no shadow at rest), the phase panel (no shadow: its open and close clip-path would cut it), count pills and markdown follow the mockup; phase colors unchanged; the error icon is `#d23f31` in both themes.
- `[hidden] { display: none !important }`: the controls now set `display`, which would beat the attribute. This also fixes the header's terminal command field showing without a project.
- `web/app.js`: `icon()` builds the 16px stroke icons with `h()` on the view switch, **Edit description** and **Merge**; `aria-pressed` on the view switch, `aria-current="page"` on the selected sidebar tab.
- `web/index.html`: `theme-color` is `#4a4ed8`.
- Terminal: `app.js` sets no xterm theme, so nothing changed there.
- Contrast: text and muted text are at least 4.5:1 on every surface in both themes. Light `--muted` is `#5c5e84`, a bit darker than the mockup's `#5f6187`, which was 4.49:1 on the selected feature. Accent text: 5.0:1 or more (light `#4a4ed8`, dark `#9497ff`). White on the gradient: 5.0:1 at its middle, 6.2:1 at the bottom.
- `npm run test:ui`: 49 pass, unchanged. Checked on `:99` in light and dark (`GTK_THEME=Adwaita:dark`) with sample repos: the board, sidebar, segmented controls and the Instructions dialog match the mockups' look. The layout (header row) stays as it was until phase 40.

## Review

| Reported | Fixed |
|---|---|
| Light `--muted` on `--hover` is 4.44:1 | No: it is 5.0:1 (`#5c5e84` on `#e6e6f3`) |
| The phase panel's new shadow never paints: the panel's clip-path cuts it | Yes: removed, noted in Result |
| No disabled state for inputs, textareas and checkboxes | Yes: dimmed, no hover ring |
| xterm sets no theme | No: as the spec says, nothing to match when `app.js` sets none |
