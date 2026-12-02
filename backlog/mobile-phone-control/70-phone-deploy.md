---
status: done
---
# Phone deploy

Publish the PWA to GitHub Pages from a public repo, built by GitHub Actions.

- Before starting, ask the user for the GitHub user and repo. Without them, block this phase.

- Workflow `.github/workflows/phone.yml`, on push to `main` touching `phone/`, `web/`, `crates/slipway-link/`, `crates/slipway-phone/`, and by hand (`workflow_dispatch`):
  - checkout; Rust stable with `wasm32-unknown-unknown`; `wasm-bindgen-cli` at the version pinned in the README (cached); `clang` (for `ring`); `npm install` for `binaryen` (`wasm-opt`);
  - `npm run build:phone`;
  - write the version (short commit hash) into `phone/sw.js`;
  - publish with `actions/upload-pages-artifact` and `actions/deploy-pages` a site with `web/` and `phone/` at its root, so the app is at `<site>/phone/`. Nothing else (no `crates/`, no `backlog/`).
- Actions pinned by full commit SHA, `permissions` limited to what the deploy needs.
- `PHONE_URL` in the desktop app set to `<site>/phone/`; the UI test from phase 40 checks the prefix.
- GitHub Pages sets no custom headers: put the `Content-Security-Policy` in a `<meta>` tag in `phone/index.html` (self, `wasm-unsafe-eval`, `connect-src` as the spike recorded: the n0 relays, `dns.iroh.link`, and `wss:`/`https:` for an own relay). Pages caches for 10 minutes, so the service worker update check can lag a deploy by that much; note it in the README.
- README: how the phone app is deployed, and that whoever controls the host controls code that can reach the desktop's terminals.
- The user creates the public repo, adds the remote, pushes from the Mac (`.git/config` is read-only here) and sets Pages to deploy from GitHub Actions.
- Check: the workflow runs, the site serves `phone/index.html`, then the hand checks from phase 60.

## Result

Repo: `modestowicz/slipway`, so `PHONE_URL` is `https://modestowicz.github.io/slipway/phone/`.

- `.github/workflows/phone.yml`: a `build` job (`contents: read`) and a `deploy` job (`pages: write`, `id-token: write`); top-level `permissions: {}`, `concurrency: pages`. Runs on `workflow_dispatch` and on a push to `main` touching `phone/**` (the WASM crate is `phone/wasm/`, there is no `crates/slipway-phone/`), `web/**`, `crates/slipway-link/**`, `Cargo.toml`, `Cargo.lock`, `.cargo/**`, `package.json`, `package-lock.json` or the workflow. Rust stable from the runner's `rustup` with `wasm32-unknown-unknown`; `wasm-bindgen-cli 0.2.130` cached by `actions/cache`; `clang` from apt; `npm install`; `npm run build:phone`; `sed` writes `${GITHUB_SHA::7}` into `phone/sw.js` and fails if it did not; `_site/` holds `web/` and `phone/` without `phone/wasm/`.
- Actions pinned by commit SHA (lightweight tags, checked with `git ls-remote`): `checkout` v7.0.1, `cache` v6.1.0, `upload-pages-artifact` v5.0.0, `deploy-pages` v5.0.1. Checkout with `persist-credentials: false`.
- CSP `<meta>` in `phone/index.html`: `default-src 'self'; script-src 'self' 'wasm-unsafe-eval'; style-src 'self' 'unsafe-inline'` (xterm.js adds `<style>` elements); `img-src 'self' data:`; `connect-src 'self'`, the n0 relays, `https://dns.iroh.link`, `wss: https:`; `object-src 'none'; base-uri 'none'`.
- UI test checks the new `PHONE_URL` prefix. README: a **Deploy** section (URL, workflow, Pages source, CSP, 10-minute cache lag, who controls the host controls code that reaches the terminals) and the workflow in the layout.
- Checks here: `npm run test:ui` 48/48. The YAML parses; the version `sed` tested on a copy of `sw.js`. Headless Chromium on a local server of the repo root with the CSP: no violations, the app shell and the pairing screen render, the WASM loads (`generateKey()`), and `https://dns.iroh.link` and `wss://euc1-1.relay.n0.iroh.link` are reached (HTTP 400 from the servers, not a CSP block).
- Not done here (needs the Mac): create the public repo `modestowicz/slipway`, add the remote, push `main`, set Pages to deploy from GitHub Actions; then check the workflow runs, the site serves `phone/index.html`, and the hand checks from phase 60.

## Review

| Reported | Fixed |
|---|---|
| `sw.js` install fills the new cache through the HTTP cache (Pages `max-age=600`), so it can store old or mixed `pkg/*` files; README described the lag wrongly | Yes: `addAll` with `cache: 'reload'`; README line rewritten |
| `npm install` in CI is not reproducible | Yes: `npm ci` (the ban is only for the container harness) |
| Rust `stable` not pinned | No: no toolchain pin elsewhere in the repo; a break shows in the run |
| Only `clang` installed, `ring` may need `llvm-ar` | No: `ring` builds here with GNU `ar` (binutils, also on the runner); the first run checks it |
| `connect-src` host entries redundant next to `wss: https:` | No: the plan asked for both: the hosts document what n0 needs, the wildcards allow an own relay |
| `cp -r web` publishes the desktop UI too | No: harmless, the repo is public; copying only parts would need upkeep when `phone/` uses more of `web/` |
| `PHONE_URL` hard-coded before the repo exists: the QR's `#pair=` ticket goes to whatever that host serves | No: the user gave `modestowicz/slipway`; only that account can publish there. Create the repo before pairing a phone |
| `img-src 'self' data:` blocks remote images in markdown on the phone | Yes: kept, noted in the README |
| A `<meta>` CSP cannot set `frame-ancestors`, so any site can frame the app | No: a framed page has separate storage, so no pairing key; no secrets are typed in it |
| `apt-get install clang` likely unneeded on ubuntu-24.04 | No: keeps the build independent of the runner image's preinstalled tools |
| README layout line for the workflow misplaced and misaligned | Yes: moved after `phone/`, aligned |
| No cargo cache, every deploy does a full LTO build | No: deploys are rare; a cache adds its own invalidation questions |
