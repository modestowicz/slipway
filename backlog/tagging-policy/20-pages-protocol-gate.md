---
status: done
---
# Pages protocol gate

Stop `pages.yml` from deploying a phone app whose protocol the released desktop app does not speak, and deploy it when the release tag is pushed.

## Files

- `.github/workflows/pages.yml`
- `CONTRIBUTING.md`: the Pages paragraph (starts with "`.github/workflows/pages.yml` publishes") and the `## Release` policy line on `VERSION`.

## Steps

1. Trigger: add `tags: ['v*']` under `on.push`, next to `branches: [main]`. GitHub does not apply `paths` filters to tag pushes, so a tag push always runs it.
2. Checkout in the `build` job: add `fetch-depth: 0` so tags are present.
3. Add a step right after checkout, before the Rust setup:

   ```yaml
   - name: Check the phone protocol matches the latest release
     run: |
       TAG=$(git describe --tags --abbrev=0 --match 'v*' HEAD 2>/dev/null) || { echo "no v* tag, skipping"; exit 0; }
       line() { grep -m1 '^pub const VERSION' ; }
       OLD=$(git show "$TAG:crates/slipway-link/src/lib.rs" | line)
       NEW=$(line < crates/slipway-link/src/lib.rs)
       if [ "$OLD" != "$NEW" ]; then
         echo "phone protocol changed since $TAG ($OLD -> $NEW): release a new version first, its tag deploys Pages" >&2
         exit 1
       fi
   ```

   Keep `NEW` non-empty: fail if `grep` finds no line in the working tree (the constant moved).
4. `CONTRIBUTING.md`: in the Pages paragraph, say it also runs on a `v*` tag push, and that it fails without deploying while `VERSION` in `crates/slipway-link/src/lib.rs` differs from the one in the latest `v*` tag. Update the `## Release` line on `VERSION` to point to this check.

## Tests

No CI here. Run the step's script locally in the repo (bash): it must pass on the current branch. Then change `VERSION` in a scratch copy of the check (point `NEW` at a temp file with `pub const VERSION: u32 = 2;`) and confirm it fails. Validate the YAML parses: `python3 -c 'import yaml,sys; yaml.safe_load(open(".github/workflows/pages.yml"))'` (install `python3-yaml` if missing).

## Result

- `pages.yml`: checkout with `fetch-depth: 0`; the protocol check step right after checkout. It compares `VERSION` with the highest `v*` tag by version (`git tag --sort=-v:refname`), and fails with its own message when either side has no `VERSION` line.
- Changed from the plan after review: no `tags: ['v*']` trigger. A tag push starts Pages and `release.yml` together, so the phone app could go live before the desktop release exists or when its build fails, and a tag on an older commit would deploy an old site. Instead Pages runs on `workflow_run` after `Release` completes, only when it succeeded, and deploys `main`'s tip. (`release.yml` publishes with `GITHUB_TOKEN`, so a `release: published` trigger would never fire.) `workflow_run` runs in the default branch's context, so the `github-pages` environment needs no tag rule.
- `CONTRIBUTING.md`: the Pages paragraph describes the release trigger and the check; the `## Release` line on `VERSION` points to it.
- Tests: YAML parses. On this branch (it predates the tags) and against all tags: the repo passes; a tree with `pub const VERSION: u32 = 2;` fails with `phone protocol changed since v0.2.0 (...)`; a tree without the constant fails with `no VERSION in crates/slipway-link/src/lib.rs`; a tag without the file fails with `no VERSION in <tag>'s ...`. Not run on GitHub.
- Phase 10 fixes from this review: `\r?\n` in the `Cargo.toml` and `Cargo.lock` patterns (CRLF checkouts); the bad-version test matches the usage message. `npm run test:scripts`: 3 pass.

## Review

| Reported | Fixed |
|---|---|
| A tag push deploys Pages before (or without) a successful desktop release | Yes: `workflow_run` after a successful `Release` |
| A tag on an older commit deploys an old site over `main` | Yes: the release trigger deploys `main`'s tip |
| `git describe` finds the nearest reachable tag, not the latest release | Yes: highest `v*` tag by version |
| Empty `OLD` (tag without `VERSION`) reported as a protocol change | Yes: own error message |
| `set-version.mjs` patterns fail on CRLF checkouts | Yes: `\r?\n` |
| `set-version.mjs` crashes with ENOENT outside the repo root | No: `npm run` always runs it from the package root, and nothing is written |
| `90-security.md` says to run `slipway-security`, `CLAUDE.md` says to check directly; the branch's `CLAUDE.md` differs from `main` | No: the `CLAUDE.md` and agent workflow changes are the user's own commits, outside this phase |
| Bad-version test does not check the failure reason | Yes: matches the usage message |
