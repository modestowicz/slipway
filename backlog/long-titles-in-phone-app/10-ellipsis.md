---
status: done
---
# Single-line top bar titles

Make the phone app's top bar title one line with an ellipsis, so long feature or phase titles no longer make the bar taller.

## Styles (`phone/style.css`)

- `.top h1`: replace the 2-line clamp (`display: -webkit-box; -webkit-box-orient: vertical; -webkit-line-clamp: 2; overflow-wrap: anywhere`) with `white-space: nowrap; overflow: hidden; text-overflow: ellipsis`. Keep `flex: 0 1 auto; min-width: 0` so the title shrinks and the back button and `extra` (error icon, terminal note) keep their size (`.top > :not(h1) { flex: none; }`).
- `.terminal-screen .top h1`: drop the overrides now in the base rule (`-webkit-line-clamp: 1; overflow-wrap: normal; word-break: break-all`); keep `font-size: 17px`.
- The title skeleton (`span.skeleton.title` inside `h1`) must keep its size on one line.

## Tests and docs

- No automated test: CSS only. Check by hand in WebKit at 320 px width with a long feature title and a long phase title: feature, phase, new feature, edit description, merge and terminal screens, plus a feature with an error icon. The bar height must match the Projects screen.
- CONTRIBUTING.md, Phone app, Top bar: "the title, clamped to 2 lines" becomes "the title, on one line with an ellipsis".

## Result

- `.top h1` is one line: `overflow: hidden; white-space: nowrap; text-overflow: ellipsis`, replacing the 2-line `-webkit-box` clamp and `overflow-wrap: anywhere`. `flex: 0 1 auto; min-width: 0` stay, so the back button and the error icon or terminal note keep their size.
- `.terminal-screen .top h1` keeps only `font-size: 17px`; its one-line overrides are now in the base rule.
- CONTRIBUTING.md: the top bar title is on one line with an ellipsis.
- Checked in WebKitGTK MiniBrowser (narrowest window 447 px) on a static page using `phone/style.css`: Projects bar with logo, a long title with an error icon, a short title and the title skeleton all have the same bar height; the long title ends with an ellipsis before the error icon. The terminal bar's long title ends with an ellipsis before `Offline`. Open checks: 320 px width (MiniBrowser's window does not go narrower than 447 px), the live app over a paired desktop on each screen, and dark theme (no color change).

## Review

| Reported | Fixed |
|---|---|
| CONTRIBUTING.md says the terminal bar shows the folder name, but `app.js` shows the feature's title once known | Yes |
| Result reports a 447 px static-page check, not the planned 320 px live-app check | Yes: Result lists the open checks; 320 px needs a real phone or another browser |
| Truncated titles have no way to show the full text | No: planned (meta.md); no hover on a phone, and the lists show full titles |
| `.top h1` comment does not say `min-width: 0` is needed for the ellipsis | Yes |
