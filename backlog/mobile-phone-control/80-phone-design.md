---
status: done
---
# Phone design

The phone app (`phone/`) still has the look of the desktop before the UI redesign on `main`. Match it to the new design:

- `phone/style.css`: the desktop's color tokens (light and dark, tints of the icon's navy), phase colors, filled controls with inset shadows, the gradient primary button, the segmented control for Backlog / Archive, cards with the status strip, column-style group headings with a count pill, the dashed empty state. Touch targets stay at least 44 px.
- The feature list shows the same status dot as the desktop sidebar: `featureStatus` and `statusDot` move from `web/app.js` to `web/shared.js`.
- The projects screen shows the Slipway brand (logo and name) above its title, as the sidebar does.
- `theme-color` and the manifest's colors from the new palette; the PNG icons in `phone/icons/` regenerated from the new `web/icon.svg`.

## Result

- `phone/style.css` takes the desktop's `:root` tokens and dark block (minus the sidebar and title bar ones), with a comment to keep them in sync. Controls are filled with inset shadows, primary buttons use the icon's gradient, Backlog / Archive is the desktop's segmented control, status groups are tinted columns with a square swatch and a count pill, cards have the 3px status strip, the empty state is the dashed box, and the folder name is a code pill. Touch targets stay at least 44 px; the white-on-red banner and error icon use `#d23f31` in both themes, as on the desktop.
- `featureStatus` and `statusDot` moved from `web/app.js` to `web/shared.js`; the phone's Backlog list shows the dot. The projects screen starts with the brand (logo and name).
- `theme-color` follows the background per color scheme; the manifest takes the new accent and background. `phone/icons/` re-rendered from the new `web/icon.svg` with `rsvg-convert` (installed `librsvg2-bin` in the container).
- Checked in WebKitGTK's MiniBrowser at phone width, light and dark, with a fake `api.js` fed with the real desktop's command results (projects, features with the dot, feature with grouped phases). Pairing through n0's relay timed out from the container, so the real connection was not rechecked. `npm run test:ui` (53) and `npm run test:phone` (4) pass.

## Review

| Reported | Fixed |
|---|---|
| Backlog / Archive tabs only 38 px high, under the 44 px touch target | Yes: 44 px |
| White on the gradient's top stop `#6a6ef5` is about 4.1:1 | No: same primary button as the desktop; changing it is a design change for both |
| Input borders (`--border-strong`) under 3:1 | No: the desktop's tokens; the focus ring and fill mark the fields |
| Light status colors under 3:1 for the status dot | No: the desktop's phase colors, taken from the icon; the dot has an accessible name |
| Status dot about 1.5 px below the title's first line | Yes: `top: 17.5px` |
| `--chevron` and `--backdrop` unused | Yes: removed |
| `#d23f31` hard-coded for the error banner and icon | No: same as the desktop, white on the dark theme's `--danger` is only 3:1 |
