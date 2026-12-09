---
status: done
---
# Reformat

Run `cargo fmt --all` from the repo root. It reformats every workspace member (`crates/*`, `src-tauri`, `phone/wasm`) with the existing `rustfmt.toml`; do not change `rustfmt.toml`.

Files expected to change: `crates/slipway-core/src/git.rs`, `crates/slipway-core/src/lib.rs`, `crates/slipway-core/tests/git.rs`, `crates/slipway-core/tests/write.rs`, `crates/slipway-link/src/lib.rs`, `src-tauri/src/main.rs`, `src-tauri/src/phone.rs`, `src-tauri/src/terminal.rs`.

Check:

- `cargo fmt --all -- --check` exits 0.
- `git diff -w --stat` shows only whitespace and line-break changes, plus reordered or regrouped `use` items.
- `cargo test` passes and `cargo check --workspace` builds.

The phase commit holds only the reformat and this phase file: no code changes beyond formatting.

## Result

`cargo fmt --all` reformatted the 8 expected files; `rustfmt.toml` unchanged. All hunks are line wrapping and `use` reflow, plus one match arm turned into a block (`{ return ...; }`). `cargo fmt --all -- --check` exits 0, `cargo test` passes, `cargo check --workspace` builds.

## Review

| Reported | Fixed |
|---|---|
| No findings. | |
