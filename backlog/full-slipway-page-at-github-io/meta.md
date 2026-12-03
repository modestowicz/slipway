# Full Slipway page at GitHub.io

We need a full product page of Slipway at Github.io. Nicely looking, with logo, short product information, phone app link and if possible - ability to download built binaries for all supported platforms.

## Plan

### Decisions

- **Site**: the product page is the root of the existing GitHub Pages site, `https://modestowicz.github.io/slipway/`, next to `web/` and `phone/` that are already published there. Its source is a new `site/` folder (`index.html`, `style.css`, screenshots), copied to the site root by the Pages workflow. No build step, no framework, no external fonts or scripts.
- **Look**: the app's own look: its color tokens (light and dark), `system-ui` font, the logo `web/icon.svg`, and real screenshots of the app.
- **Downloads**: GitHub Releases of `modestowicz/slipway`, built by a new workflow on a pushed `v*` tag. Every asset has a fixed name without the version, so the page links to `https://github.com/modestowicz/slipway/releases/latest/download/<name>` and needs no change per release.
- **Platforms**: macOS universal `.dmg`, Windows x64 installer `.exe` (NSIS), Linux x86_64 and aarch64 `.AppImage` and `.deb`.
- **Signing**: none. The page and README show the one-time steps to open an unsigned app on macOS and Windows.
- **License**: the repo becomes open source under MIT (user's choice), replacing "All rights reserved". The vendored libraries keep their own licenses (xterm.js and marked: MIT, jsQR: Apache-2.0).
- **Phone app link**: the page links to `phone/` and explains that pairing starts from the desktop's **Phone** button.
- **Order**: the release workflow lands before the page, and the user pushes the first tag, so the page's download links work when it goes live.
