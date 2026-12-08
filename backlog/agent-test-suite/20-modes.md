---
status: done
---
# Tested modes

Every mode got the same fixture, prompt, model (`claude-opus-5-5`) and the user's plugins.

## Modes

- `subagents`: the shipped orchestrator workflow. The main session only planned, committed and ran the shipped `.claude/agents/slipway-*` subagents (developer, reviewer, copywriter, designer, security) through the Agent tool, resuming a role's subagent across phases.
- `headless`: the same instructions, with a `### Mode` override: "running" an agent meant a `slipway-agent <name> "<input>"` call, a wrapper that started `claude -p --agent <name>` as a child process. Run with `--disallowedTools Agent`. Children's usage was added to the run's.
- `single`: one session did every role itself, with its own self-review of each staged diff and a final security check. Run with `--disallowedTools Agent`, no agent files.
- `single with reviewer` (`shipped` in the suite): the single-agent workflow that replaced the orchestrator (`30-workflow.md`): one session plans and implements, a resumed review agent reviews each phase's staged diff.

## Variants tried

- First runs planned the `notes` feature in advance; later every mode planned from `meta.md` alone.
- `single` with a "bad stored data" hint in its review checklist, then without it (fair review): the hint lifted it by 2 to 3 points.
- `subagents` without the `skills:` preloaded into the reviewer and security agents: about +2 to +4 points, no data loss.
- `subagents` and `headless` were dropped after the final run, when `single with reviewer` replaced them.
