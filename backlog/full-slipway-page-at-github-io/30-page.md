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
