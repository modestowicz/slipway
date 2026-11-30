---
status: done
---
# Mockups

Three images of the redesigned feature view, for approval before any app change: `examples/mockup-macos.png`, `mockup-windows.png`, `mockup-linux.png`.

## Prototype

`examples/mockup.html`: one static page, no app code, no network. It loads nothing but `../web/icon.svg`. A URL fragment picks the platform and theme: `#os=macos&theme=dark`, `#os=windows&theme=light`, `#os=linux&theme=dark`.

- Desktop backdrop (a soft gradient, like the examples) with a 1200x800 window centered on it, with rounded corners and a shadow. macOS: 10px radius. Windows 11: 8px radius, 1px border. Linux (GNOME): 12px radius.
- Window buttons: macOS traffic lights drawn as 12px circles at the sidebar's top left. Windows and Linux: the app's own `.window-controls` buttons (same SVGs as `web/index.html`) at the right end of the main area's top row.
- Sample data: project `Slipway`, a second project in the select, four open features in the sidebar (one selected), the selected feature `UI redesign` with its path, a collapsed 4-line description, **Edit description** and **Merge** buttons, and a board with cards in all four columns (one card with an error icon).
- Layout and controls follow the decisions in `meta.md`:
  - Sidebar (260px), top to bottom: title bar row (traffic lights on macOS, brand on others, the **Preferences** icon button at its right end), brand row on macOS, project select with the `+` button, Backlog / Archive segmented control, **New feature** button, feature list.
  - Main: top row with the feature title, the Backlog / Terminal switch and (Windows, Linux) the window buttons; below, the path, description, actions and board.
- Design tokens as CSS custom properties on `:root`, in the same names as `web/style.css` (`--bg`, `--panel`, `--surface`, `--accent`, ...) plus new ones as needed (`--sidebar`, `--accent-gradient`), for light and dark.
- Controls: 32px high, 8px radius; primary buttons filled with the accent gradient and a 1px inner highlight; secondary buttons a filled `--surface` without the heavy border and drop shadow; icon buttons ghost (no fill until hover); inputs and selects filled with a subtle inset border and an accent focus ring; segmented controls with a sliding filled pill. Cards: 12px radius, a 1px border, a status color stripe, a soft shadow only on hover.

## Rendering

Render each variant in `MiniBrowser` (from WebKitGTK, in `/usr/lib/*/webkit2gtk-4.1/`) on display `:99`, maximized, at a known window size, then capture it with `import -window <id>` and crop to the backdrop with `convert`. Each image about 1600x1067, PNG, under 1 MB (lower the size or colors if larger). Close MiniBrowser afterwards.

Check each image by reading it: no clipped text, the window buttons where the decisions say, the logo clearly visible on all three.

## Done when

The three PNGs and `mockup.html` are committed in `examples/`. Document in `## Result` what each image shows and anything that differs from the decisions in `meta.md`.

## Result

- `examples/mockup.html`: the prototype. The fragment (`#os=…&theme=…`) picks the variant when opened in a browser; it defaults to macOS dark.
- `examples/render.sh`: renders the three images. MiniBrowser drops URL fragments, so it renders each variant from a temporary copy with the parameters inlined, captures display `:99` and crops off MiniBrowser's toolbar.
- `examples/mockup-macos.png` (dark): traffic lights at the sidebar's top left with the Preferences gear at the right end of that row; the brand (28px logo and "Slipway") in its own row below; project select with the `+` button; Backlog / Archive segmented control; gradient **New feature** button; feature list with a status dot per feature. Main: title row with the Backlog / Terminal switch, path, collapsed description, **Edit description** and a disabled **Merge**, the board.
- `examples/mockup-windows.png` (light) and `mockup-linux.png` (dark): the brand and the gear share the sidebar's top row; the app's window buttons sit at the right end of the main title row, after the view switch.

Differences from the plan:

- The Preferences button is in the sidebar's top row, not at the bottom: on macOS this fills the empty space right of the traffic lights (item 2 of the description). Its icon is sliders, since a gear read as a sun (theme toggle) at 16px. `meta.md` is updated.
- Dark surfaces are tints of the icon's navy (`#0e0e24` to `#25255a`), not its literal `#100f4a` / `#26278a`, which are too saturated for large areas. Accent text on dark is a lighter `#9497ff`, since the gradient's `#6a6ef5` is below 4.5:1 on those surfaces; filled accents use the gradient. `meta.md` is updated.
- The error icon keeps `#d23f31` in the dark theme too: white on the dark `--danger` is 3:1.
- Images are 1440x858 (the container display is 1440x900, minus MiniBrowser's toolbar), not about 1600x1067; the window is still 1200x800.
- Fonts are Noto Sans and DejaVu Sans Mono (the only ones in the container). The app uses `system-ui`: SF Pro on macOS, Segoe UI on Windows, the desktop font on Linux.
- New in the mockup, not in the plan: a status dot before each feature in the sidebar (blocked if any phase is blocked, else in progress if any is, done if all are done, else todo), and icons on the view switch and action buttons. Both are open for approval.

## Review

| Reported | Fixed |
|---|---|
| Cards have a shadow at rest; the spec says only on hover | Yes |
| No accent focus ring | Yes: `:focus-visible` outline, and a ring on focused inputs and selects |
| Backlog / Archive tabs have no href or selected state for assistive tech | Yes: `href` and `aria-current="page"` |
| Backlog / Terminal switch shows its state by class only | Yes: `aria-pressed` |
| Feature status dots are color only; light status colors under 3:1 on the sidebar | Partly: each dot has `role="img"` and a label. The colors stay, as decided (phase colors unchanged); the dot is a hint next to the name, not the only place the status shows |
| Error icon is read as "!" | Yes: `role="img"` and `aria-label`, as in the app |
| White on dark `--danger` in the error icon is 3:1 | Yes: the icon uses `#d23f31` in both themes |
| White on the gradient's top stop is 4.1:1 | No: the label sits mid-gradient, at about 5:1 |
| Dark surfaces and accent are not the icon's literal navy and gradient | Yes: documented as a deviation, `meta.md` says tint |
| Dark `--todo` differs from the app's | Yes: back to `#7d849a` |
| Gear icon reads as a sun | Yes: sliders icon |
| "Show more" has no `aria-expanded` | Yes |
| Decorative SVGs lack `aria-hidden` | Yes |
| `render.sh`: MiniBrowser path unchecked | Yes |
| `render.sh`: silent sed substitution | Yes: checks the inlined params |
| `render.sh`: fixed sleep before capture | No: MiniBrowser gives no load signal; marked as a shortcut in the script |
| `render.sh`: window picked by order, unchecked | Yes: searched by the browser's pid, fails if none |
| `render.sh`: WebKit child processes may survive | Yes: children killed first |
| `render.sh`: temp file left on failure | Yes: removed by an `EXIT` trap |
| `render.sh`: 42px crop unexplained | Yes: commented |
| Spec text still says the gear is at the bottom | Yes |
| Result misses deviations | Yes: navy tint, dark accent and error icon added (todo color and card shadow now match the plan) |
| Is the navy literal or a tint? | Tint: `meta.md` updated |
