# Scrolling in phone app bug

While scrolling the terminal content in the phone app, the scroll is often stuck. Happens mostly while scrolling near the center of the window, doing it near the right edge seems to work better.

## Cause

xterm.js 5.5 (`web/vendor/xterm/xterm.js`) scrolls touch gestures in JavaScript. Its `touchstart` and `touchmove` listeners sit on the `.xterm` element. `touchmove` sets `.xterm-viewport`'s `scrollTop` by the finger's delta and calls `preventDefault()`, so there is no native scrolling and no momentum. While the program in the terminal has mouse tracking on (`coreMouseService.areMouseEventsActive`), xterm skips both listeners. A touch on `.xterm-screen` (most of the terminal) then scrolls nothing, because `.xterm-screen` is not scrollable and is not inside `.xterm-viewport`. Only the strip at the right edge, where `.xterm-viewport` (the scroll container, under the screen) is the touch target, scrolls natively. That matches the report: stuck in the center, better at the right edge.

## Decisions

- Make every touch in the terminal scroll `.xterm-viewport` natively, as the right edge does: `.xterm-screen` gets `pointer-events: none` in the phone app's CSS, so the viewport under it is the touch target. A capture-phase `touchstart`/`touchmove` listener on `.xterm-box` stops their propagation, so xterm's own touch handlers never run or call `preventDefault()`. xterm already follows the viewport's native `scroll` event to move the buffer.
- Mouse events (taps, mouse reports to programs) still reach xterm: its mouse listeners sit on `.xterm`, an ancestor of the viewport, and compute coordinates from `.xterm-screen`'s rectangle.
- Out of scope: sending touch scrolls to a program with mouse tracking on as wheel reports. Touch scrolls the terminal's scrollback, as the right edge does today. The vendored xterm is not edited.

## User checks

- On an iPhone, in the installed phone app, open a feature's terminal with more output than fits. Swipe up and down in the center of the terminal: it scrolls with momentum, as near the right edge, both before and after the program turns mouse tracking on.
- On the iPhone, a tap on the terminal still opens the on-screen keyboard, and the key buttons still type.
- On the iPhone, a long press on the terminal offers Paste, and pasting types the text into the terminal.
- On the iPhone, in `less` or another full-screen program, a swipe in the center scrolls it.
- On an Android phone with the installed app, a swipe down at the top of the terminal's history does not reload the app (pull to refresh).
