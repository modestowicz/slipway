---
status: done
---
# Security check

Run `slipway-security` on `git diff main...HEAD`. Verify each finding and add each confirmed one to `meta.md` as a line starting with `WARNING:`. Document the findings and verdicts under `## Result`.

If the session started before `.claude/agents/` existed and the agent is not available, restart the session, or run a `general-purpose` agent with the body of `.claude/agents/slipway-security.md` as its prompt.

## Result

`slipway-security` on `git diff main...HEAD`: no new dependencies, build scripts, network hosts or secrets. Findings and verdicts:

| Finding | Verdict |
|---|---|
| `set_instructions` with `apply` writes `.claude/agents/*.md` into every open feature of every project | Confirmed: `WARNING:` in `meta.md`. Opt-in through the Preferences checkbox, as planned |
| The developer agent has every tool except `Agent` | Not added: it has no more than the main session, and Claude Code's permission settings still apply to it |
| `add_agents` follows a symlinked `.claude` or `.claude/agents`, so files can land outside the project | Confirmed: `WARNING:` in `meta.md`. Low risk: it only creates new files, never replaces one |
| The reviewer and security agents have `Bash`, limited to reading only by their prompt | Not added: the permission settings gate their commands as for the main session; the diff they read is the session's own work |
| `git add -A` before review and commit can stage untracked secrets that `.gitignore` misses | Confirmed: `WARNING:` in `meta.md` |
| The designer's `Write` has no path limit | Not added: the permission settings gate its writes as for the main session |
