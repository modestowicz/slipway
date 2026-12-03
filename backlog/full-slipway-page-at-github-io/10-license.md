---
status: done
---
# MIT license

Make the repo open source under MIT, so the binaries and the source can be used and shared.

- `LICENSE` at the repo root: the standard MIT text, `Copyright (c) 2026 Marcin Modestowicz`.
- `license = "MIT"` in the `[package]` of `crates/slipway-core`, `crates/slipway-link`, `src-tauri` and `phone/wasm`.
- `"license": "MIT"` in `package.json`, and `"license": "MIT"` plus `"copyright": "Copyright (c) 2026 Marcin Modestowicz"` in `bundle` of `src-tauri/tauri.conf.json` (shown in the `.deb` metadata and the macOS About box).
- README **License** section: MIT, link to `LICENSE`; the vendored libraries in `web/vendor/` keep their own licenses (each folder has its `LICENSE`).
- Check: `cargo test` (the manifests still parse), `npx tauri build --debug --no-bundle` accepts the config.

## Result

- `LICENSE`: standard MIT text, `Copyright (c) 2026 Marcin Modestowicz`.
- `license = "MIT"` in the four crates' `[package]`; `"license": "MIT"` in `package.json` (and its root entry in `package-lock.json`); `copyright` and `license` in `bundle` of `src-tauri/tauri.conf.json`.
- README **License**: MIT with a link to `LICENSE`, replacing "All rights reserved"; the vendored libraries keep their own licenses, each in its folder's `LICENSE`.
- Checks: `cargo test` passes; `cargo metadata` reports `MIT` for all four packages; `npx tauri build --debug --no-bundle` builds. The container disk was full (335 MB free), so the first link failed; removing `target/debug/incremental` freed enough space.

## Review

| Reported | Fixed |
|---|---|
| `licenseFile` in `tauri.conf.json` is not in the spec and adds an untested license page to the Windows installers | Yes: removed |
| `## Result` does not list `licenseFile` | Yes: moot, `licenseFile` removed |
| README calls marked "MIT", but its `LICENSE` also has the Markdown.pl BSD notice | Yes: README now points to each folder's `LICENSE` without naming licenses |
| xterm `addon-fit.js` has no `LICENSE` of its own | No: same xterm.js repo, covered by the xterm `LICENSE` in that folder |
