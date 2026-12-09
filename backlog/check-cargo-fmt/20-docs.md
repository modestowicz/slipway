---
status: done
---
# Docs

Document the format check so contributors and agents run it.

- `CONTRIBUTING.md`, `## Tests` block: add `cargo fmt --all -- --check   # formatting, per rustfmt.toml; cargo fmt --all fixes it`. Add one line after the block: `rustfmt` ships with the default rustup profile; on a minimal toolchain run `rustup component add rustfmt`.
- `CLAUDE.md`, `## Running in this container`: change the last item to run `cargo fmt --all` and `cargo test` after Rust changes.

Check: `cargo fmt --all -- --check` still exits 0.

## Result

`CONTRIBUTING.md` lists `cargo fmt --all -- --check` in the `## Tests` block, with the `rustup component add rustfmt` note after it. `CLAUDE.md` now says to run `cargo fmt --all` and `cargo test` after Rust changes. `cargo fmt --all -- --check` exits 0.

## Review

| Reported | Fixed |
|---|---|
| No findings. | |
