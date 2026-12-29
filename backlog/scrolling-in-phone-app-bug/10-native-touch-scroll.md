---
status: done
---
# Native touch scroll

Let every touch in the phone app's terminal scroll xterm's viewport natively. See `meta.md` for the cause.

- `phone/style.css`: next to `.xterm-box`, add `.xterm-box .xterm-screen { pointer-events: none; }` with a one-line comment: the viewport under the screen gets the touch, so it scrolls natively with momentum.
- `phone/app.js`, `renderTerminal`: on `el` (the `.xterm-box`), add capture-phase listeners for `touchstart` and `touchmove` that call `e.stopPropagation()` (passive, no `preventDefault()`), with a one-line comment: xterm's own touch handlers scroll in JS without momentum and do nothing while mouse tracking is on. Add them once, where `el` is made.
- Check that a tap still focuses xterm's textarea (keyboard opens) and mouse reports still work. If `pointer-events: none` stops the focus, find where xterm focuses (its `mousedown` listener on `.xterm` or on `.xterm-screen`) and adjust the approach, still without editing the vendored file.
- `CONTRIBUTING.md`: one line in the phone app section on why the terminal disables xterm's touch handling (native viewport scroll).

## Done when

- `npm run test:phone` passes.
- A scratchpad Chrome check (`web-browser` with patchright, touch emulation): a page that loads `web/vendor/xterm/xterm.js`, `web/vendor/xterm/xterm.css` and `phone/style.css`, builds the same `.xterm-box` with the listeners from `renderTerminal` and writes 300 lines. A touch scroll gesture (CDP `Input.synthesizeScrollGesture`, `gestureSourceType: 'touch'`) at the center of the terminal changes `term.buffer.active.viewportY`. It does so again after `term.write('\x1b[?1000h')` (mouse tracking on). Before the fix, the same gesture at the center leaves `viewportY` unchanged with mouse tracking on.
- In the same page, a tap at the center makes xterm's `.xterm-helper-textarea` the `document.activeElement`.
- The iPhone checks in `meta.md` (user check).

## Result

Hand-off: `phone/style.css` (`.xterm-box .xterm-screen { pointer-events: none; }`) and `phone/app.js` `renderTerminal` (capture, passive `touchstart`/`touchmove` listeners on the `.xterm-box` that stop propagation). `CONTRIBUTING.md` explains why, in the Phone app section. The vendored xterm is not edited.

- `npm run test:phone`: passed (3 pass, 1 skipped: the WASM test, skipped until `npm run build:phone`).
- Chrome check (scratchpad page, touch emulation): `Input.synthesizeScrollGesture` sent only `touchstart` in this Chrome, so the swipe uses CDP `Input.dispatchTouchEvent` (start, 10 moves of 15 px, end) at the center, from `viewportY` 100. Before the fix: tracking off 100 to 90, tracking on (`\x1b[?1000h`) 100 to 100 (stuck, the bug). After the fix: tracking off 100 to 88, tracking on 100 to 89. Passed.
- Tap at the center: `.xterm-helper-textarea` is `document.activeElement`, before and after the fix. Passed.
- Extra: with mouse tracking on, a mouse click at the center still sends reports to the program (2 reports: press and release) after the fix. Passed.
- iPhone checks in `meta.md`: user check, not run.
