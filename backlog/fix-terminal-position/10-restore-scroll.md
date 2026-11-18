---
status: done
---
# Restore the terminal scroll on reattach

## Change

In `web/app.js`, `attachTerminal`: when the terminal was already opened (a reattach, not the first `term.open`), after `t.fit.fit()` resync the viewport with the public API:

```js
const y = t.term.buffer.active.viewportY;
t.term.scrollToTop();
t.term.scrollToLine(y);
```

Why it works (xterm 5.5.0): each call that moves `buffer.ydisp` fires `onScroll`, which calls `viewport.syncScrollArea()`. The position differs from the recorded one, so the viewport refreshes on the next animation frame: it re-measures its height (it measured 0 if output came while detached) and sets `scrollTop = ydisp * rowHeight`. By that frame `ydisp` is back at `y`. `isUserScrolling` ends as before: `scrollToTop` sets it, `scrollToLine(y)` clears it only when `y` is the bottom.
Superseded, see Result: with `y` 0 `scrollToTop` moves nothing, so output that came while away is missing from the scroll area. The code moves to `baseY` instead when `y` is 0.

Comment the why in one line above it. If the test shows the refresh frame runs before the element is laid out, run the three lines in a `requestAnimationFrame` instead.

## UI tests

In `tests/ui/app.test.js`, after `exit shows the code, and Terminal starts a new process` (a `cat` process runs for `new-feature`):

- Helper: send input without focus, also while the terminal is detached: `window.__TAURI__.core.invoke('terminal_write', {project: 'Example', feature: 'new-feature', data})`, `data` the bytes of `1\n2\n…\n200\n`. `cat` and the PTY echo make 400 lines, far more than the rows.
- Helper: the viewport state, `.terminal .xterm-viewport` `scrollTop`, `clientHeight`, `scrollHeight`.
- Test 1, no new output: write the lines, wait for `200` on screen, navigate to `broken` and back. Wait a frame or two. The viewport is at the bottom (`scrollTop + clientHeight` within 1 px of `scrollHeight`), the screen shows `200`. Set `scrollTop = 0` and wait: the screen shows the start of the output (the worktree path line from `pwd`), so the user can scroll to the top.
- Test 2, new output while away: scroll back to the bottom, navigate to `broken`, write `201`…`300`, navigate back. The viewport is at the bottom and the screen shows `300`.
- Test 3, scrolled up: set `scrollTop = 0`, navigate away and back. `scrollTop` is still 0 and the screen still shows the start of the output.
- Also cover Backlog/Terminal switching in one of them (`show-backlog`, `show-terminal`), the other path that detaches the element.

Run the new tests before the fix first: they must fail on `main`'s code, or they do not reproduce the bug. Then `npm run test:ui`.

## README

`README.md`, Terminal section: "the terminal keeps its screen" becomes "the terminal keeps its screen and scroll position".

## Manual check

WKWebView (macOS) and WebView2 (Windows) are checked by hand: scroll after switching features, with and without new output.

## Result

- `web/app.js`, `attachTerminal`: on a reattach, after `fit()`, the buffer moves away from its position and back with `scrollToLine`, so xterm syncs its viewport (`scrollTop`, scroll area height) again. The planned `scrollToTop()` did not cover a terminal scrolled to the top: at `viewportY` 0 nothing moved, and output that came while away was missing from the scroll area. At 0 it now moves to `baseY` and back instead.
- Position kept: scrolled up stays on the same lines; at the bottom stays at the bottom, also with new output.
- `tests/ui/app.test.js`: 4 tests (switch features with no new output, then scroll to the top; output written with `terminal_write` while another feature is shown; scrolled up across Backlog/Terminal with new output; scrolled to the middle). All 4 fail with the resync disabled. `npm run test:ui`: 42 pass.
- Known limit: any re-render while the terminal is shown (a watcher event) also detaches and reattaches its element, so it also runs the resync. The resync keeps the position, but a scrollbar drag in progress at that moment may be cut off.
- `README.md`: the terminal keeps its screen and scroll position.
- Not checked: WKWebView (macOS) and WebView2 (Windows), by hand.

## Review

| Reported | Fixed |
|---|---|
| Re-renders while the terminal is shown detach it and run the resync, which may cut off a scroll in progress | No: the detach already happens on every re-render and lost the position before; the resync restores it in the same task. Not detaching on re-render is a larger change to `render()`. Noted as a known limit in Result |
| The trick depends on xterm 5.5.0 internals, not named in the code | Yes: the comment names xterm 5.5.0 and the `onScroll` sync |
| With `viewportY` and `baseY` both 0 nothing resyncs | No: no scrollback, so there is nothing to scroll; the next output resyncs |
| Test 2 waits a fixed 300 ms for output written while away | No: no hook reads the detached buffer without new test-only code; with the resync disabled the test fails at the step after the return, so the output did arrive before it |
| Test 3 shows the terminal right after writing, without waiting for the output | Yes: the same 300 ms wait as test 2 |
| Plan test 3 switched features, the test uses Backlog/Terminal; no middle-position case | Partly: Backlog/Terminal is on purpose (the other detach path; tests 1 and 2 switch features). Added a test for a terminal scrolled to the middle |
| `untilScreenHas` duplicates `untilScreen(n, 2)` | No: the PTY echoes all input lines before `cat` prints them, so the last number shows once; `untilScreen(n, 2)` failed. Commented the helper |
| Plan "Why it works" still describes `scrollToTop` at `y` 0 | Yes: marked as superseded by Result |
