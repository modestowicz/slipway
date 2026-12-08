---
status: done
---
# Test suite

The agent test suite, as it was built under `tests/agents/`. Removed after the final run (see `40-results.md`).

## Implementation

- Runner `npm run test:agents` (`run.js`, `lib.js`): `--modes`, `--fixtures`, `--runs`, `--model`, `--budget` (`--max-budget-usd`), `--timeout`, `--allow-host`. Every (fixture, mode, run) ran in parallel as `claude -p --output-format json --permission-mode bypassPermissions` in its own temp repo, so it refused to start outside a container without `--allow-host`.
- Run setup: the fixture app copied to a new git repo on `main`, the `<app>-<feature>` worktree with the feature's `meta.md` and the mode's instructions block committed as the setup commit. One prompt (`prompt.md`): plan alone, record every decision in `meta.md`, commit the plan, implement it, end with a `RESULT:` line.
- Fixtures (`fixtures/<name>/`: `app/`, `backlog/<feature>/meta.md`, hidden `acceptance.test.js`, `fixture.json`):
  - `notes`: a small Notes app (plain ES modules, no dependencies) and the `tags-and-search` feature. 10 acceptance tests.
  - `expenses`: an Expenses tracker of about 900 lines with tests and the `budgets` feature (budgets with rollover, recurring entries, storage v3). The description fixed the public interface, so the acceptance tests could call any plan's code. 22 acceptance tests on month ends, boundaries, rollover chains, duplicates and old saved data.
- Measured per run: cost (`total_cost_usd`), input, output, cache read and cache write tokens, turns, minutes. Checked: phases `done`, commits, clean tree, the fixture's `npm test`, the acceptance tests (kept outside the run), a `## Review` table in every phase but the security one, the `RESULT:` line.
- Per agent, from the Claude Code transcripts of each worktree: role, resumes, turns, peak and last context (input + cache read + cache write of a message), cost. A subagent's cost was estimated by splitting the run's cost by token weight.
- Hang guard: a session with a final `RESULT:` and an unchanged transcript for 3 minutes got `SIGTERM`, then `SIGKILL`.
- Output: `<tmpdir>/slipway-agent-tests/<timestamp>/` with each run's repo, `results.json` and `results.md` tables.
- `agent-tests` skill (`.claude/skills/agent-tests/`): ran the suite, then scored each run's quality from 1 to 5 on a fixed rubric (plan, correctness, robustness, tests, simplicity, review, security) from its plan, review tables, diff and acceptance failures.
- Unit tests (`npm run test:agents:unit`) ran every mode against `fake-claude.js`.
