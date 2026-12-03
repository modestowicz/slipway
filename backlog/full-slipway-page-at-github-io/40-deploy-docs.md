# Deploy and docs

Publish the page with the existing Pages workflow and update the docs.

- Rename `.github/workflows/phone.yml` to `pages.yml` (`name: Pages`): add `site/**` to the push paths, and `cp -r site/. _site/` after copying `web` and `phone`. The environment URL becomes the site root. Phone build steps unchanged.
- README:
  - top: link to the page;
  - **Install**: download from the page or Releases (asset list), first-open steps for unsigned apps, then the current build-from-source steps;
  - **Known limits**: drop "The phone app's address is a placeholder until it is deployed" (it is deployed); keep no signing / notarization / auto-update.
- CONTRIBUTING: **Deploy** section for `pages.yml` (page, `web/`, `phone/`), project layout lines for `site/` and `release.yml`, `npm run test:site` in the tests list.
- The user merges to `main` and pushes from the Mac; the workflow deploys. Check: `https://modestowicz.github.io/slipway/` serves the page, `phone/` still works, download links resolve (after the first release).
