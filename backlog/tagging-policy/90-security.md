---
status: done
---
# Security check

Run `slipway-security` on `git diff main...HEAD`.

## Result

Checked `git diff main...HEAD` directly, as `CLAUDE.md` says for the security phase. No findings, so no `WARNING:` in `meta.md`.

- Dependencies: none added; `package-lock.json` unchanged.
- npm scripts: `version:set` and `test:scripts` run local Node files only; no install or postinstall scripts.
- `scripts/set-version.mjs`: reads and writes 8 fixed manifest paths relative to the current directory (the repo root under `npm run`); no network, no spawned processes.
- `tests/scripts/set-version.test.js`: copies the manifests into a new `os.tmpdir()` folder, runs the script there with `execFileSync('node', ...)` (no shell), and deletes only that folder.
- `.github/workflows/pages.yml`: runs on GitHub, not the host. The new `workflow_run` trigger fires only after the repo's own `Release` workflow, checks out `main` (no input from the triggering run), and keeps `contents: read` and `persist-credentials: false`. The check step runs `git` and `grep` on the checkout only.
