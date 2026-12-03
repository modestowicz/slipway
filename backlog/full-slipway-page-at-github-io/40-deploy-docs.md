---
status: done
---
# Deploy and docs

Publish the page with the existing Pages workflow and update the docs.

- Rename `.github/workflows/phone.yml` to `pages.yml` (`name: Pages`): add `site/**` to the push paths, and `cp -r site/. _site/` after copying `web` and `phone`. The environment URL becomes the site root. Phone build steps unchanged.
- README:
  - top: link to the page;
  - **Install**: download from the page or Releases (asset list), first-open steps for unsigned apps, then the current build-from-source steps;
  - **Known limits**: drop "The phone app's address is a placeholder until it is deployed" (it is deployed); keep no signing / notarization / auto-update.
- CONTRIBUTING: **Deploy** section for `pages.yml` (page, `web/`, `phone/`), project layout lines for `site/` and `release.yml`, `npm run test:site` in the tests list.
- The user merges to `main` and pushes from the Mac; the workflow deploys. Check: `https://modestowicz.github.io/slipway/` serves the page, `phone/` still works, download links resolve (after the first release).

## Result

- `.github/workflows/phone.yml` renamed to `pages.yml` (`name: Pages`): `site/**` and its own new path in the push paths, `site/` contents copied to `_site/` (before `web` and `phone`, so those win), `npm run test:site` before deploy, environment URL is the site root. Phone build steps unchanged.
- README: a link to the product page under the tagline. **Install** lists the six release assets (from the page or the latest release), the first-open steps for the unsigned apps, then the build-from-source steps. **Known limits** no longer calls the phone app's address a placeholder; no signing, notarization or auto-update stays.
- CONTRIBUTING: new **Pages** section (workflow triggers and what lands at `/`, `/phone/`, `/web/`); the phone **Deploy** section points to it. Project layout lines for `pages.yml`, `release.yml`, `release-notes.md`, `site/` and `tests/site/`; `npm run test:site` in the tests list.
- Checked here: the YAML parses, `npm run test:site` passes. Deploy is checked after the user merges to `main` and pushes from the Mac: `https://modestowicz.github.io/slipway/` serves the page, `phone/` still works, download links resolve.

## Review

| Reported | Fixed |
|---|---|
| The page's **Build from source** link goes to README `#install`, which now starts with downloads | Yes: README `### Build from source` heading, page links to `#build-from-source` |
| `npm run test:site` does not run in CI | Yes: step in `pages.yml` before the copy |
| `site/` copied last could overwrite `web/` or `phone/` | Yes: `site/` copied first |
| Page and release notes show only the amd64 `.deb` command | Yes: "(`arm64` on ARM)" added to both |
| A pre-release tag becomes "latest" | No: no pre-release tags planned (same as phase 20) |
| README download part does not say git is needed | Yes: the git paragraph moved before **Build from source**, so it covers both |
