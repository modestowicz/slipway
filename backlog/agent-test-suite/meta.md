# Agent test suite

We need to test our backlog and agent workflow. For that we would need to create a test suite. Below is my idea, challenge it if you see any weak points.

Compare:

1. One agent running the whole process
2. Agent using subagents according to Slipway definitions
3. Agent spawning headless claude instead of subagents but using Slipway definitions

What should be compared: token usage, 5 hour plan usage, possibly output quality.

Use bootstrapped web app with backlog feature (some moderately complicated, max 3 phases task), packed into zip. Unzipped for each test.

Use headles claude with specific instructions on the workflow and the needed response structure to run all three suites.

Test run can be done by an agent as well - claude code instance that human runs, runs the test suite in turn, compares results (cost, possibly quality) and presents the results as a table.

## Decisions

- Three modes, same fixture, same top-level prompt, same model and settings (the user's plugins included, so the agents' `skills:` resolve):
  - `single`: one session does every role itself. The Slipway instructions get an override: "running" an agent means reading `.claude/agents/<name>.md` and doing that role in the same session, in its input and output format. Run with `--disallowedTools Agent`.
  - `subagents`: the instructions as Slipway ships them; agents run through the Agent tool.
  - `headless`: an override makes "running" an agent a `slipway-agent <name> "<input>"` call: a wrapper that starts `claude -p --agent <name>` as a child process. Run with `--disallowedTools Agent`.
- The overrides are appended after the `### Agents` section of the shipped instructions, so all modes follow the current text and only the meaning of "run" and "resume" changes.
- The fixture is plain files in `tests/agents/fixture/`, not a zip: reviewable in diffs. Each run copies it to a new temp folder and makes a fresh git repo: the app on `main`, the feature worktree on its branch with the plan committed. Equivalent to unzipping, without a binary in the repo.
- The fixture feature is already planned (3 phases plus security). Runs measure implementation only: planning asks the user questions, and headless runs have no user.
- The runner is a Node script (`npm run test:agents`), not an agent: it runs the modes one after another, collects the results and prints the table. No tokens spent on running the suite itself.
- Plan usage: the API-equivalent cost (`total_cost_usd`) and tokens from `claude -p --output-format json` are the proxy. The 5-hour percentage is not measured: other sessions distort it. In `headless` mode, the children's usage is added to the orchestrator's.
- Quality: objective checks only, no LLM judge. Hidden acceptance tests (kept outside the run folder, so the agent never sees them), phases `done`, one commit per phase, clean tree, the fixture's own tests, a `## Review` table in each phase, the final `RESULT:` line.
- Runs per mode: `--runs N`, default 1; with N > 1 the table shows the mean and the min–max.
- Runs use `--permission-mode bypassPermissions`, so the script refuses to start outside a container unless given `--allow-host`.
- Real runs spend plan usage. The first ones ran one mode per 5-hour plan window (Pro plan).

## Decisions: larger fixture

- A second fixture, `expenses`: an existing Expenses tracker web app (plain JS, no dependencies, about 800 to 1000 lines with tests) and an unplanned feature, "Budgets and recurring entries". The `notes` fixture stays as it is, so the first results stay comparable.
- In `expenses` runs, the main agent plans the feature itself, then implements it: the run's `meta.md` holds only the feature description. The prompt tells it to make the plan's decisions alone and record them in `meta.md`, as nobody answers questions.
- The feature description fixes the public interface (module, function names, data shapes) and the rules, so the hidden acceptance tests can call it whatever plan the agent makes. The acceptance tests target the rules' edge cases (month ends, boundaries, rollover chains, duplicates, old saved data).
- The harness takes `--fixture notes|expenses` (default `notes`). Each fixture is a folder `tests/agents/fixtures/<name>/` with `app/`, `backlog/<feature>/`, `acceptance.test.js` and `fixture.json`.
- Checks that depended on the notes plan are general now: `## Review` in every phase but the highest-numbered (the security phase), phase count from the files.
- No `## Design` phase in the fixture: SVG quality has no objective check.
- Each mode runs once on `expenses`, one mode per 5-hour window, as on `notes`.

## Decisions: agent-run suite

Requested after the first runs on both fixtures (2026-12-06): resume subagents across the feature, plan in every mode, run both fixtures at once, and have an agent run the suite and judge the results.

- Shipped workflow (`INSTRUCTIONS` in `crates/slipway-core/src/write.rs`, kept equal to this repo's `CLAUDE.md` block): the orchestrator resumes the feature's subagent of a role every time that role is needed again, in later phases too. It starts a new one only when the context that subagent used last time makes a fresh start cheaper, and notes why in the phase's `## Result`. The developer and reviewer agent files say how to take a later phase or diff when resumed. This branch merged `main` first, which renamed `DEFAULT_INSTRUCTIONS` to `INSTRUCTIONS`.
- Every mode plans: both fixtures give only `meta.md` (the task description), and one prompt asks to plan, commit the plan, then implement. The `notes` fixture drops its phase files and `planned` from `fixture.json`; its `## Decisions` becomes `## Requirements`, as the acceptance tests depend on it.
- `single` gets its own instructions, not the shipped team rules: the backlog format part of the shipped block (up to `### Agents`), then `tests/agents/modes/single.md` with its own planning and implementing rules (self-review of the staged diff per phase, a final security check, no agents). No `.claude/agents/` in its worktree. `subagents` stays as shipped; `headless` keeps its `### Mode` override.
- Context and cost per agent come from the Claude Code transcripts of each run's worktree (`<config dir>/projects/<cwd slug>/`: the main session's `.jsonl`, its `subagents/agent-*.jsonl` with `agent-*.meta.json` naming the type, and the `headless` children's own sessions). Context of a turn = input + cache read + cache write tokens of that assistant message. Cost: real `total_cost_usd` for each `claude -p` session; for a subagent, an estimate that splits the run's cost by token weight (input 1, cache write 1.25, cache read 0.1, output 5), marked as estimated.
- `slipway-agent` prints `CONTEXT: <tokens>` (the agent's last context) after `SESSION:`, so the `headless` orchestrator can apply the resume rule as the `subagents` one does from the Agent tool's usage line.
- The suite runs every fixture and mode by default, all runs in parallel: each has its own temp repo, worktree, transcripts folder and `children/`, so they do not share state. Only wall-clock minutes may drift a little when the API is busy. A rate limit shows in a run's result and fails only that run. The one-mode-per-window rule is dropped: earlier runs fit one 5-hour window.
- An agent runs the suite: the project skill `.claude/skills/agent-tests/SKILL.md`. It starts `npm run test:agents` (which spawns the `claude -p` runs, so their setup, timeouts and measurements stay deterministic), waits, then reads each run's worktree (plan, review tables, `git diff main...HEAD`, acceptance failures) and scores its quality against a fixed rubric. It answers with one summary table per fixture: cost, time, context per agent, objective checks and quality scores, and a short verdict.

## Decisions: single-agent workflow

Requested after the final three-mode run (2026-12-08): the final run showed `subagents` and `headless` cost 2–2.5× `single` for 0–2 quality points. The only gain came from an independent reviewer whose real findings got fixed. Revert `2416eeec` (Improve agent workflow) by hand, keeping the work built on it later (the Restore button, `real_path` symlink safety), then adjust.

- One agent plans and implements every phase itself. No orchestrator, developer, copywriter, designer or security agent. Copy, design and security checks may come back later as skills.
- Slipway ships no agent files: `AGENTS`, `add_agents`, `replace_agents` and this repo's five `.claude/agents/slipway-*.md` go. The review uses another agent with the default review skill if there is one, as before `2416eeec`.
- The review agent is started once per feature and resumed (`SendMessage` with its ID) for each later phase's diff.
- A crash, data-loss or bad-input finding cannot be rejected as out of scope: fix it, or add a phase for it below the security phase and say so in the `## Review` table.
- The security check is the last phase (`90-security.md`), done by the main agent itself; confirmed risks become `WARNING:` lines in `meta.md`.
