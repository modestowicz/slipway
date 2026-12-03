---
status: done
---
# Product page

The page itself, in `site/`, served at the root of the Pages site.

- `site/index.html` and `site/style.css`. One page, sections:
  1. **Header**: logo (`web/icon.svg`, relative path, since `web/` is published next to it), name, links to Download, Phone app and GitHub.
  2. **Hero**: name, tagline ("A desktop kanban board for AI coding agents working in git worktrees."), two-sentence summary from the README, a primary **Download for <OS>** button and a link to the other platforms, a screenshot of the board.
  3. **How it works**: the README's four-step flow (create feature, agent plans, agent implements phase by phase, merge), short.
  4. **Features**: live board from markdown files; built-in terminal per feature; phone control (iroh, end-to-end encrypted); squash merge; agent instructions in `CLAUDE.md`. One or two lines each, a terminal screenshot.
  5. **Download**: one row per asset (the fixed names from phase 20), the requirement (git installed), and the first-open steps: macOS: open once, then **System Settings > Privacy & Security > Open Anyway** (or `xattr -dr com.apple.quarantine /Applications/Slipway.app`); Windows: **More info > Run anyway** in SmartScreen; Linux: `chmod +x` the AppImage, or `sudo apt install ./Slipway-linux-amd64.deb`. Links to all releases and to building from source (README).
  6. **Phone app**: what it does, link to `phone/`, pairing starts from **Phone** in the desktop app.
  7. **Footer**: GitHub repo, README as documentation, MIT license.
- Download button: a few lines of inline JS pick the visitor's OS from `navigator.userAgentData?.platform` or `navigator.userAgent` (Mac, Windows, Linux; Linux arm cannot be told apart reliably, so it shows x86_64 with the arm link beside it). Without JS, or on a phone, the button links to the Download section.
- Style: the color tokens of `web/style.css` (copied, light and dark via `prefers-color-scheme`), `system-ui`, `--accent-gradient` for the primary button; status colors (`--todo` … `--done`) as accents in How it works. Responsive down to 360 px, no horizontal scroll. `<title>Slipway</title>`, a meta description, Open Graph title, description and image (the board screenshot), favicon `web/icon.svg`.
- Screenshots in `site/img/`, taken in this container: a demo repos folder in the scratchpad with one project and a feature whose phases cover all four statuses, `npm run tauri dev`, window 1200×800, `import -window <id>`. Board light, board dark (`GTK_THEME=Adwaita:dark`, if WebKitGTK follows it; else light only), terminal. Shown with `<picture>` per color scheme. Compress (`optipng` or `pngquant` from apt), under 300 KB each.
- Test `tests/site/page.test.js` (`node --test`, script `test:site` in `package.json`): every asset name the release workflow produces has a `releases/latest/download/<name>` link in `site/index.html`, and every local `src`/`href` in the page points to an existing file in `site/`, `web/` or `phone/`.
- Check: serve a copy of the site layout (`site/` contents plus `web/` and `phone/`) with `python3 -m http.server`, open it in headless Chromium if available (else WebKitGTK through a small browser on `:99`), screenshot at 1280 and 375 px wide, light and dark; record in the result.

## Result

- `site/index.html` and `site/style.css`: header, hero, How it works, Features, Download, Phone app and footer, as planned. No external fonts or scripts; the inline script sets the hero button to the visitor's OS (Linux adds a **Linux ARM64** button). Without JS or on a phone, the button goes to `#download`.
- Screenshots in `site/img/` (`board-light`, `board-dark`, `terminal-light`, `terminal-dark`, 25–35 KB each after `pngquant`), taken from the app with a demo repos folder (project `Acme`, features `OAuth login` with all four statuses and `Wishlist`). WebKitGTK follows `GTK_THEME=Adwaita:dark`, so dark shots exist for both.
- `tests/site/page.test.js` (`npm run test:site`): every `assets:` name in `release.yml` has a `releases/latest/download/<name>` link; every local `src`, `href` and `srcset` exists in `site/`, `web/` or `phone/`. Passes.
- Check: the site layout (`site/` contents plus `web/` and `phone/`) served with `python3 -m http.server`, viewed in WebKitGTK's MiniBrowser on `:99` (no Chromium in the container), light and dark, at 1280 px and at the browser's minimum width of 447 px (375 px not reachable with MiniBrowser; the narrow layout applies below 760 px). No horizontal scroll; the check found sections without vertical spacing (`.wrap` padding won over `main > section`), fixed.

## Review

| Reported | Fixed |
|---|---|
| iPadOS Safari sends a Mac user agent, so an iPad gets the `.dmg` button | Yes: `maxTouchPoints > 1` with a Mac user agent counts as a phone or tablet |
| `scroll-behavior: smooth` ignores reduced motion | Yes: only under `prefers-reduced-motion: no-preference` |
| `scroll-margin-top: 60px` too small when the header wraps at narrow widths | Yes: 104px below 760px |
| White text on the gradient's top stop `#6a6ef5` is about 4.1:1 | Yes: the primary button's top stop is `#5b5fe8` (about 4.9:1) |
| White step numbers on status colors fail 4.5:1 | Yes: numbers are `#17172e` in both schemes |
| Asset names in the inline script are not tested | Yes: every `Slipway-*.dmg/exe/AppImage/deb` name in the page must be a release asset (case-insensitive, so a wrong case fails) |
| `#fragment` links are not checked | Yes: each must match an `id` in the page |
