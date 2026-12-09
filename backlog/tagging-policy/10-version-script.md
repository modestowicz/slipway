---
status: done
---
# Version script and policy

Add `npm run version:set X.Y.Z`, which sets the app version everywhere, and document the tagging policy.

## Files

- New `scripts/set-version.mjs` (Node, no dependencies, ES module).
- `package.json`: scripts `"version:set": "node scripts/set-version.mjs"` and `"test:scripts": "node --test tests/scripts/*.test.js"`.
- New `tests/scripts/set-version.test.js`.
- `CONTRIBUTING.md`: `## Release` section, the test command list near the top, and the project layout block (`scripts/`, `tests/scripts/`).

## Steps

1. `scripts/set-version.mjs <version>` works on the current directory (the repo root):
   - Reject an argument that is not `X.Y.Z` (digits only): print `usage: npm run version:set X.Y.Z` to stderr and exit 1, with no file changed.
   - JSON files, parsed and written back with 2-space indent and a trailing newline: `src-tauri/tauri.conf.json` (`version`), `package.json` (`version`), `package-lock.json` (`version` and `packages[""].version`).
   - `Cargo.toml` files: `src-tauri/Cargo.toml`, `crates/slipway-core/Cargo.toml`, `crates/slipway-link/Cargo.toml`, `phone/wasm/Cargo.toml`. Replace the first `version = "..."` line of the `[package]` table only; leave dependency versions alone.
   - `Cargo.lock`: the `version = "..."` line right after `name = "slipway-app"`, `"slipway-core"`, `"slipway-link"` and `"slipway-phone"`.
   - Fail (exit 1, message names the file) when any expected field or line is missing, before writing anything: read and edit all texts in memory first, then write.
   - Print one line: `version set to X.Y.Z`.
2. Test in `tests/scripts/set-version.test.js` with `node:test`: copy the 8 files into a temp directory, run the script there (`child_process.execFileSync('node', [script, '1.2.3'], { cwd })`), and check every field above is `1.2.3` and a dependency version in a `Cargo.toml` is unchanged. Also check a bad argument (`1.2`) exits non-zero and changes nothing.
3. `CONTRIBUTING.md` `## Release`: replace step 1 with `npm run version:set X.Y.Z` and a commit on `main`. Add the policy above the steps:
   - Tag by milestone, by hand, when `main` holds enough to ship; a merged feature needs no tag.
   - Semver before 1.0: minor (`0.Y.0`) for features or a phone protocol change, patch (`0.y.Z`) for fixes only.
   - A change of `VERSION` in `crates/slipway-link/src/lib.rs` needs a minor bump and a release right after the merge (phase 20 adds the Pages check; mention it in one line there).
4. Add `npm run test:scripts` to the test command list in `CONTRIBUTING.md`.

## Tests

`npm run test:scripts`. Run `npm run version:set 0.1.0` in the repo and check `git status` shows no change.

## Result

- `scripts/set-version.mjs`: validates `X.Y.Z`, edits all 8 files in memory, then writes them. JSON files are edited as text (the `"version"` line at the expected indent) and then parsed to check each field, not re-serialized: `JSON.stringify` would reformat the hand-formatted `tauri.conf.json`. `Cargo.toml`: the first `version = ` line inside `[package]`. `Cargo.lock`: the line after each `name = "slipway-*"`.
- `package.json`: `version:set` and `test:scripts`.
- `tests/scripts/set-version.test.js`: sets `1.2.3` on a temp copy and checks every field, a dependency version and the trailing newline; `1.2` exits non-zero with every file unchanged.
- `CONTRIBUTING.md`: tagging policy and step 1 in `## Release`, `npm run test:scripts` in the test list, `scripts/` and `tests/scripts/` in the layout.
- `npm run test:scripts`: 3 pass. `npm run version:set 0.1.0` in the repo leaves `git status` clean apart from this phase's files.
- Review fixes: the version must have no leading zeros (`0.01.0` is rejected); a JSON field that a replace hit but did not set reports `not updated`; a new test removes `version` from `phone/wasm/Cargo.toml` and checks the script fails naming it and writes nothing; `CONTRIBUTING.md` names the exact crates the script updates.

## Review

| Reported | Fixed |
|---|---|
| Version check accepts leading zeros (`0.02.0`), which Cargo rejects | Yes |
| Fixed crate list while docs say `crates/*`: a new crate would be skipped silently | Yes: docs name the crates and say a new one goes into the script's lists |
| No test for failing before any write when a field is missing | Yes |
| A field found but not set is reported as `not found` | Yes: `not updated` |
| Writes are not atomic: a failing `writeFileSync` leaves some files updated | No: needs a write error on files in a git checkout; `git checkout` restores them, and rename-based writes are more code than the risk |
