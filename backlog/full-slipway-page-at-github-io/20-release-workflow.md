---
status: blocked
---
# Release workflow

Build the desktop app for every platform on a version tag and publish it as a GitHub Release with fixed asset names.

- `.github/workflows/release.yml`, on `push` of tags `v*` and `workflow_dispatch` with a `tag` input (to rebuild a release). Same style as `phone.yml`: top-level `permissions: {}`, actions pinned by full commit SHA (check with `git ls-remote`), `checkout` with `persist-credentials: false`, `npm ci`.
- `build` job, `contents: read`, a matrix:

  | Runner | Command | Assets (renamed to) |
  |---|---|---|
  | `macos-15` | `rustup target add aarch64-apple-darwin x86_64-apple-darwin`, `npx tauri build --target universal-apple-darwin --bundles dmg` | `Slipway-macos-universal.dmg` |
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

## Result

- `.github/workflows/release.yml`: a `check` job (tag is `v` plus the `tauri.conf.json` version) runs first, so a wrong tag fails before the builds. Then come the four-runner `build` matrix and the `release` job. `release` creates the release, or uploads with `--clobber` when it already exists. That covers a `workflow_dispatch` rebuild and a rerun after a partial upload. Each build installs Rust stable, as `phone.yml` does.
- Linux apt list from the Tauri v2 prerequisites page (`libwebkit2gtk-4.1-dev build-essential curl wget file libxdo-dev libssl-dev libayatana-appindicator3-dev librsvg2-dev`). `patchelf` is not needed: the local AppImage build ran without it.
- `.github/release-notes.md`: how to open the unsigned apps. `gh` puts `--notes-file` text before the generated notes, not after them.
- `src-tauri/tauri.conf.json`: the `.deb` depends on `git`.
- CONTRIBUTING **Release** section: version bump (`tauri.conf.json`, `package.json`, the `Cargo.toml` files, lock files), tag push from the Mac, asset names.
- Checked here: the YAML parses. The action SHAs match `git ls-remote`. `npx tauri build --bundles appimage,deb` on arm64 built `Slipway_0.1.0_aarch64.AppImage` and `Slipway_0.1.0_arm64.deb` (Depends: `git, libwebkit2gtk-4.1-0, libgtk-3-0`). The rename step found and renamed both.

## Review

| Reported | Fixed |
|---|---|
| `--generate-notes` puts the `--notes-file` text first, not appended as the plan says | No: that order reads better; recorded in Result |
| `patchelf` missing from the apt list | No: the local AppImage build works without it |
| Tag check runs only after all four builds | Yes: separate `check` job, `build` needs it |
| Rerunning `release` after a partial upload fails on `gh release create` | Yes: `gh release view` picks upload or create |
| Rust toolchain is the runner image default | Yes: `rustup toolchain install stable` step. Node stays the image default: `npm ci` only warns about `engines` |
| CONTRIBUTING bump list misses `package.json` and lock files | Yes |
| `.deb` does not depend on `git` | Yes: `bundle.linux.deb.depends` |
| Pre-release tags would become "latest" | No: no pre-release tags planned |

## Blocked

The macOS and Windows jobs run only on GitHub. The user pushes this branch and a test tag `v0.1.0` from the Mac, then records the run here.

First run (tag `v0.1.0`): Windows and both Linux jobs passed. macOS failed with "The configuration 'macos-14-arm64-us-default' is not supported": GitHub retired the `macos-14` image on 2026-11-02. Switched to `macos-15`.
