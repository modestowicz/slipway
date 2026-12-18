---
status: done
---
# Offline screen copy

User-facing copy for the offline screen and banner, asked for after the first look: no raw error reasons (`timed out`), an intro over the hints, friendlier wording. After the second look: styled like a feature description (plain `.markdown` text, one color, no dashed panel), and no **Try again** button or note, since the banner already says it keeps trying.

## Done when

- The offline screen in Chrome (real WASM, test server stopped) shows the new copy; screenshot inspected.
- The outdated case (mocked `api.js`) shows the update copy without hints or button; screenshot inspected.
- `npm run test:phone` passes.

## Result

`phone/app.js`: `offlineReason` (the raw reason) became `offlineFailed` (a flag); the reason is no longer shown. Screen: `Connecting to your computer…` with `If this takes a while, check that:`, then `Can't reach your computer` with `Please check that:`; hints `Slipway is open on your computer.`, `Your computer is awake and online. Turn on Keep awake in Slipway so it doesn't go to sleep.`, `Your phone is online.`; button **Try again** (`Connecting…` during a try); note `Slipway also keeps trying on its own.` Outdated: `Slipway needs an update` and a sentence on updating Slipway on the computer and reloading, without hints, button or note. Banners: `Can't reach your computer. Trying again…` and `Update Slipway on your computer, then reload this app.` `phone/style.css`: the intro lines up left with the hints; the outdated text stays centered. README updated.

- Offline screen in Chrome: passed, screenshot inspected.
- Outdated case: passed, screenshot inspected.
- `npm run test:phone`: passed, 4 of 4.

Second look: `renderOffline()` now renders a `.markdown` block (`h2` heading, intro `p`, hints `ul`) like a feature description; the `.offline` styles, the **Try again** button and the note are gone, and `offlineState()` only sets the heading, the intro and the hints' `hidden`. README updated.

- Offline screen and outdated case in Chrome: passed, screenshots inspected (one text color, left-aligned, no panel or button).
- `npm run test:phone`: passed, 4 of 4.
