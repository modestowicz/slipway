---
status: done
---
# Alt buffer swipe

Found in review: a swipe in the alternate buffer (less, vim, htop, full-screen TUIs) still does nothing, because that buffer has no scrollback for the native viewport scroll, and the touch listeners keep xterm's own handlers from running. This already happens on `main`.

- `phone/app.js`, `renderTerminal`: the capture `touchstart` listener keeps the finger's `clientY`. While `xterm.buffer.active.type === 'alternate'`, the capture `touchmove` listener sends a `WheelEvent` (`deltaY` = the finger's move, up = positive) to `xterm.element`. xterm handles it as a wheel: arrow keys without mouse tracking, wheel reports with it.
- `CONTRIBUTING.md`: the Phone app line on touch scrolling covers the alternate buffer.

## Done when

- A scratchpad Chrome check (touch emulation, CDP `Input.dispatchTouchEvent` swipe at the center): in the alternate buffer (`\x1b[?1049h`), the swipe sends arrow keys through `onData`, and wheel reports with mouse tracking on (`\x1b[?1000h\x1b[?1006h`). Before the change it sends nothing.
- The phase 10 checks still pass.
- `npm run test:phone` passes.
- On an iPhone, a swipe in `less` scrolls the file (user check).

## Result

Hand-off: only `phone/app.js` `renderTerminal` changed. The two capture listeners from phase 10 now also track the finger and send wheel events in the alternate buffer. Bubble listeners on the same element would never run, because the capture listener stops propagation first.

- Alternate buffer swipe (finger down by 150 px): before the change, 0 inputs sent. After: 9 inputs, `\x1b[A` without mouse tracking, and SGR wheel-up reports `\x1b[<64;23;16M` with tracking on. Passed.
- Phase 10 checks after the change: main-buffer swipe at the center, tracking off 100 to 89, tracking on 100 to 88 (before the fix: 100 to 90, and 100 to 100, stuck). A tap focuses `.xterm-helper-textarea`. A mouse click with tracking on sends 2 reports. Passed.
- `npm run test:phone`: passed (3 pass, 1 skipped, WASM).
- iPhone swipe in `less`: user check, not run.
