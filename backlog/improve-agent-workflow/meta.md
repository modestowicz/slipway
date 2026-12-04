# Improve agent workflow

We need to improve agent workflow in slipway backlog based implementation development:

1. Last phase (security check) should be planned as a separate, last phase, done by a specialized sub agent and reviewed by the main orchestrator agent.
2. 5hr window usage check should be removed, it is not helpful with simultaneous agent work anyway.
3. The whole workflow should be based on the team of agents:

- The main agent (orchestrator) should be responsible for planning, creating, editing and updating of the backlog, running subagents, assesment of the result of their work, answering to their questions. 
It is solely responsible for talking with subagents and organizing their work (subagents cannot spawn other subagents), so plan and phases should take that into account. Only questions and decisions about the plan itself should require human answer. The agent should use caveman and ponytail skills.
- The developer agent should be responsible for implementation of the code. The agent should use caveman and ponytail skills.
- The reviewer agent should be responsible for implementation of the code. It should be given the exact scope of the code it should review (only the changes provided in the last iteration) and should not check further. Should return short result in a form of a table: when, what, why. The agent should use caveman and ponytail skills.
- The text content creator agent should be responsible for creating copies and translate them. Texts should be high quality, product-like, good-UX, user-targeted messages. Agent should be only given a brief and return the text.
- The graphic designer agent should be responsible for creating svg images based on provided criteria (e.g. app domain, its personality, visual direction, constraints). Should be given the criteria, asked to create 3 proposals of icon or ui design and return them to the main orchestrator that could then approve or ask for another set with updated criteria. The agent should use caveman skill.

The workflow should go like that:
- orchestrator creates a plan based on description, asks human a questions, gets decisions
- orchestrator starts implementation
- orchestrator runs developer agent, providing it with the phase scope
- developer agent should provide the code and let orchestrator know when done
- orchestrator should provide the code to the reviewer agent
- reviewer agent returns the result
- orchestrator do review assesment, fixes issues that it confirms and proceeds to the next phase

Orchestrator should resume developer or reviewer agent with previous context if needed and if it makes sense from the context handling efficiency standpoint.

The key is context efficiency and keeping subagents scoped and minimal (clearly defined input, the same output), so they are cost effective on a Claude Code Pro plan.

This feature should probably only require changes in worktree CLAUDE.md and AGENTS.md addon. However, it should be checked if further improvements can be made (e.g. code maps). This is a high planning effort feature.
## Decisions

- Slipway ships five subagent definitions as Claude Code project agents: `slipway-developer`, `slipway-reviewer`, `slipway-copywriter`, `slipway-designer`, `slipway-security`. Their source of truth is this repo's `.claude/agents/`; `slipway-core` embeds them with `include_str!` as the defaults.
- Slipway writes each agent file into a feature worktree's `.claude/agents/` when the file is missing: on feature creation, on description save, and when Preferences applies the instructions to all open features. It never overwrites an existing file, so edits made in the repo are kept and reach new features through `main`. The agents are not editable in Preferences.
- The agents preload the caveman and ponytail skills through the `skills:` frontmatter (`caveman:caveman`, `ponytail:ponytail`), as the description asks per role; the copywriter has none. Phase 10 checks that an agent still launches when a preloaded skill is not installed.
- All agents run on the session's model (`model: inherit`).
- Only the developer loads `CLAUDE.md` (it needs the project's rules); the others set `omitClaudeMd: true` and get everything from their input. The developer cannot spawn agents (`disallowedTools: Agent`); the reviewer and security agents have read and shell tools only, the copywriter `Read`, the designer `Read, Write`.
- Fixed inputs and outputs: developer `STATUS / CHANGED / TESTS / NOTES`; reviewer `Where | What | Why` table; security `Where | Risk | Why` table; copywriter `<key>: <text>` lines; designer one `<path>: <idea>` line per proposal.
- Review scope: the orchestrator stages the phase's changes and gives the reviewer `git diff --cached` without `backlog/`; a re-review after fixes gets only `git diff` (the changes since staging).
- Code maps: each phase file lists the files and functions to change, so the developer does not explore. No generated repo-wide map: it goes stale, and the plan already names what each phase touches. The orchestrator uses the built-in Explore agent for broad searches while planning.
- Design proposals go to `backlog/<feature>/design/` (the app ignores non-`.md` files and folders there); the orchestrator copies the chosen file into place and deletes the folder before the commit.
- The security check becomes the last planned phase (`90-security.md` here). Features planned before this change, without such a phase, still get the check once all phases are done.

WARNING: Preferences > Instructions with **Also replace them in all open features** (`set_instructions` with `apply`, `src-tauri/src/main.rs`) writes `.claude/agents/*.md` into every open feature of every project. Claude Code sessions there then load these agents, the developer agent with every tool except `Agent`.
WARNING: `add_agents` (`crates/slipway-core/src/write.rs`) follows a symlinked `.claude` or `.claude/agents` in a worktree, so new agent files can land outside the project. It never replaces an existing file.
WARNING: The instructions tell the orchestrator to stage with `git add -A` before review and commit (`DEFAULT_INSTRUCTIONS`, `CLAUDE.md`). Untracked files that `.gitignore` misses, such as `.env` or credentials, go into the phase commits and the merge to `main`.
