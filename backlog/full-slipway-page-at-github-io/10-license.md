# MIT license

Make the repo open source under MIT, so the binaries and the source can be used and shared.

- `LICENSE` at the repo root: the standard MIT text, `Copyright (c) 2026 Marcin Modestowicz`.
- `license = "MIT"` in the `[package]` of `crates/slipway-core`, `crates/slipway-link`, `src-tauri` and `phone/wasm`.
- `"license": "MIT"` in `package.json`, and `"license": "MIT"` plus `"copyright": "Copyright (c) 2026 Marcin Modestowicz"` in `bundle` of `src-tauri/tauri.conf.json` (shown in the `.deb` metadata and the macOS About box).
- README **License** section: MIT, link to `LICENSE`; the vendored libraries in `web/vendor/` keep their own licenses (each folder has its `LICENSE`).
- Check: `cargo test` (the manifests still parse), `npx tauri build --debug --no-bundle` accepts the config.
