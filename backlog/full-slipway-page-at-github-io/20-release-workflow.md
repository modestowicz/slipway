# Release workflow

Build the desktop app for every platform on a version tag and publish it as a GitHub Release with fixed asset names.

- `.github/workflows/release.yml`, on `push` of tags `v*` and `workflow_dispatch` with a `tag` input (to rebuild a release). Same style as `phone.yml`: top-level `permissions: {}`, actions pinned by full commit SHA (check with `git ls-remote`), `checkout` with `persist-credentials: false`, `npm ci`.
- `build` job, `contents: read`, a matrix:

  | Runner | Command | Assets (renamed to) |
  |---|---|---|
  | `macos-14` | `rustup target add aarch64-apple-darwin x86_64-apple-darwin`, `npx tauri build --target universal-apple-darwin --bundles dmg` | `Slipway-macos-universal.dmg` |
  | `windows-2022` | `npx tauri build --bundles nsis` | `Slipway-windows-x64-setup.exe` |
  | `ubuntu-22.04` | apt: `libwebkit2gtk-4.1-dev libayatana-appindicator3-dev librsvg2-dev patchelf`, `npx tauri build --bundles appimage,deb` | `Slipway-linux-x86_64.AppImage`, `Slipway-linux-amd64.deb` |
  | `ubuntu-22.04-arm` | as above | `Slipway-linux-aarch64.AppImage`, `Slipway-linux-arm64.deb` |

  - Ubuntu 22.04, not 24.04: an AppImage runs only on a glibc as new as the build's or newer.
  - Check the Tauri prerequisites page for the exact apt list at implementation time.
  - Find the bundle by glob under `target/<target>/release/bundle/<format>/` (version and arch are in Tauri's names), fail if there is not exactly one, rename it, and upload with `actions/upload-artifact`.
- `release` job, after `build`, `contents: write`: check the tag is `v` plus `version` from `src-tauri/tauri.conf.json` (fail otherwise), download all artifacts, `gh release create "$TAG" --generate-notes --title "Slipway $VERSION" <files>`; with `workflow_dispatch`, `gh release upload "$TAG" --clobber <files>` on the existing release. Published, not a draft, so `releases/latest/download/...` points to it.
- Release notes: `--generate-notes`, plus one appended paragraph on opening the unsigned app (same text as the page).
- CONTRIBUTING **Release** section: bump `version` in `src-tauri/tauri.conf.json` (and the crates' `Cargo.toml` to match), commit on `main`, then on the Mac `git tag vX.Y.Z && git push origin vX.Y.Z`. The asset names, and that the page links to them.
- Check here: the YAML parses (`python3 -c 'import yaml…'` or `npx yaml`); `npx tauri build --bundles appimage,deb` on this arm64 container builds both bundles and the rename glob finds them. The macOS and Windows jobs can only run on GitHub: the user pushes a test tag (`v0.1.0`) from the Mac and the phase result records the run.
