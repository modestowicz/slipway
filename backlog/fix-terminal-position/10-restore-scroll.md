# Restore the terminal scroll on reattach

## Change

In `web/app.js`, `attachTerminal`: when the terminal was already opened (a reattach, not the first `term.open`), after `t.fit.fit()` resync the viewport with the public API:

```js
const y = t.term.buffer.active.viewportY;
t.term.scrollToTop();
t.term.scrollToLine(y);
```

Why it works (xterm 5.5.0): each call that moves `buffer.ydisp` fires `onScroll`, which calls `viewport.syncScrollArea()`. The position differs from the recorded one, so the viewport refreshes on the next animation frame: it re-measures its height (it measured 0 if output came while detached) and sets `scrollTop = ydisp * rowHeight`. By that frame `ydisp` is back at `y`. `isUserScrolling` ends as before: `scrollToTop` sets it, `scrollToLine(y)` clears it only when `y` is the bottom.
With `y` 0 nothing moves and nothing fires, which is right: the detached element's `scrollTop` is already 0.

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
