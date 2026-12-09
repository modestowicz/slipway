# Check cargo fmt

It seems that cargo fmt fails in the repo.
## Decisions

- `cargo fmt --all -- --check` fails on main: 17 places in 8 files, all line wrapping and import reflow from `rustfmt.toml` (`max_width = 120`, `use_small_heuristics = "Max"`). `phone/wasm` already passes.
- Reformat the whole workspace once, in its own commit with no other changes.
- Enforcement: docs only. List the check in `CONTRIBUTING.md` and `CLAUDE.md`; no CI step, no hook.
- `cargo clippy --workspace --all-targets` reports 0 warnings (Linux host, default lints). Not part of this feature.
