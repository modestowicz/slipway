---
status: done
---
# Terminal first, three buttons below

Put the full-width Terminal button first on the phone feature screen, then Edit, Merge and Remove in one row.

## Markup (`phone/app.js`, `actions()`)

- Terminal (`#terminal`, when `command` is set) goes directly in `.actions`, before a `.buttons` row.
- The `.buttons` row holds `#edit`, `#merge` (link, or disabled button with `aria-describedby` when blocked) and `#remove`, in that order.
- `#edit` label: "Edit description" becomes "Edit". Keep its `href` and the edit screen's title.
- The merge blocker `<small>` stays last, below the row.

## Styles (`phone/style.css`)

- `.actions > #terminal`: full width (`.actions` is a flex column, so it stretches; check it does).
- `.actions .buttons > *`: `flex: 1 1 0; min-width: 0`, no wrap, so the three buttons share the width equally at 320 px. Leave the shared `.buttons` rule as is, the form screens use it.

## Tests and docs

- No automated test: the phone app has none. Check by hand in a browser at 320 px width: with and without a terminal command, with Merge blocked (reason below the row) and enabled, light and dark theme.
- CONTRIBUTING.md, Phone app: describe the order (Terminal full width first, then Edit, Merge, Remove in one row) and rename **Edit description** to **Edit**. README.md needs no change.

## Result

- `actions()` in `phone/app.js`: **Terminal** (when the project has a terminal command) is a direct child of `.actions`, so the column stretches it to full width. The `.buttons` row below holds **Edit** (was "Edit description"), **Merge** and **Remove**. The blocked Merge reason stays below the row. The edit screen keeps its "Edit description" title.
- `phone/style.css`: `.actions .buttons` does not wrap, and its children are `flex: 1 1 0; min-width: 0; padding-inline: 8px`, so the three buttons have equal widths. The shared `.buttons` rule is unchanged.
- CONTRIBUTING.md, Phone app: describes Terminal full width above one row of Edit, Merge and Remove.
- Checked in Chrome headless at 320 px on a static page using `phone/style.css`, light and dark: Terminal fills the width, and Edit, Merge and Remove fit in one row with equal widths. Also checked: the row without Terminal, and a disabled Merge with its reason below the row. Not checked: WebKit (iOS) and the live app over a paired desktop.

## Review

| Reported | Fixed |
|---|---|
| At 320 px, the 14 px side padding leaves "Remove" almost no room; a wider font (Roboto on Android) would spill past the button edge because of `min-width: 0` | Yes: the row's buttons have `padding-inline: 8px` |
