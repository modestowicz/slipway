---
status: done
---
# Review and security

Review the whole branch against `main` and check it for code that could harm the host.

## Result

Fixes: `phone/style.css` gives `.xterm-box .xterm-helpers` `pointer-events: auto` and `.xterm-box .xterm-viewport` `overscroll-behavior: contain`. The alternate buffer finding became phase `20-alt-buffer-swipe.md`. `CONTRIBUTING.md` covers both.

- Chrome check after the fixes: the viewport's `overscroll-behavior-y` is `contain`, and after a right-click at the center `.xterm-helper-textarea` is the element under the pointer. Passed. The phase 10 and 20 checks were rerun and passed (see phase 20).
- Full suite for the changed code: `npm run test:phone` passed (3 pass, 1 skipped, WASM). The change is only in `phone/`, which `cargo test` and `npm run test:ui` (desktop app) do not cover, so they were not run.
- Security: `git diff main...HEAD` adds no dependencies, scripts, network access or file access. It changes only phone CSS, phone JS and docs. No warnings.
- New user checks in `meta.md`: long-press paste on the iPhone, a swipe in `less`, no pull to refresh on Android.

## Review

| Reported | Fixed |
|---|---|
| A swipe past the top or bottom chains to the page: it pans the visual viewport on iOS, and pulls to refresh on Android | Yes: `overscroll-behavior: contain` on `.xterm-viewport` |
| `pointer-events: none` on `.xterm-screen` is inherited by `.xterm-helpers` and the textarea, so paste from a long press or a right-click can break | Yes: `.xterm-helpers` gets `pointer-events: auto` |
| In the alternate buffer (less, vim) a swipe still does nothing: no scrollback, and no wheel input reaches the program (on `main` too) | Yes: phase 20 sends swipes there as wheel events |
