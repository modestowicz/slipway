# Make slipway provider agnostic

Make Slipway provider agnostic, so be ready to use Claude Code, ChatGPT Codex and Gemini Antigravity.

## Decisions

- The only Claude-specific coupling is the instructions file: Slipway writes its `<!-- slipway -->` block to `CLAUDE.md` (`add_instructions`, `replace_instructions`, `restore_workflow`, called from `create_feature` and `set_feature_description`), plus Claude-specific text in UI hints, docs and tests. The terminal command is already free text per project, so `claude`, `codex` or Antigravity's CLI run without changes.
- The block's text is already agent-neutral and stays as it is.
- The block goes to `AGENTS.md`, with the same rules as today for `CLAUDE.md`: added once, appended in place, a symlink followed only inside the worktree.
- Slipway never creates `CLAUDE.md`: without one, Claude Code reads `AGENTS.md` directly. For a `CLAUDE.md` that already exists (answer 6):
  - holding the `<!-- slipway -->` block: the block, markers included (to its end marker, or to the end of the file for an old block without one), is replaced in place by an `@AGENTS.md` line; if `CLAUDE.md` already has an `@AGENTS.md` line outside the block, the block is only removed. Text outside the markers is kept byte for byte.
  - without the block and without an import line (a line starting with `@AGENTS.md`): `@AGENTS.md` is appended after one blank line, with the same separator rules as the block; nothing in it is changed or deleted.
  - Either way Claude Code sees the block once, through the import.
  - A `CLAUDE.md` whose real path is `AGENTS.md`'s (a symlink to it) is skipped, so a file never imports itself. Links are followed only inside the worktree, as for the block.
- Slipway does not read or write `GEMINI.md`. Gemini CLI is out of scope; the README tells its remaining users to set `context.fileName` to `["AGENTS.md", "GEMINI.md"]`.
- **Restore agent workflow settings** rewrites the `AGENTS.md` block, moves or adds the `CLAUDE.md` import when needed, and commits only `AGENTS.md`, plus `CLAUDE.md` when it exists (and their link targets inside the worktree), with the existing dirty-path and ignored-path rules.
- Function signatures do not change, so the Tauri commands and the phone (which calls the same commands) need no code change; only comments and UI text change.
- Slipway still never writes to `main` itself: `main` gets the files through a feature merge.
- What each agent reads, checked in the official docs on 2026-12-20:
  - Codex reads `AGENTS.md` before doing any work. https://learn.chatgpt.com/docs/agent-configuration/agents-md
  - Claude Code reads `AGENTS.md` only when there is no `CLAUDE.md`; with a `CLAUDE.md` it reads `AGENTS.md` only through an import, so a block left in `CLAUDE.md` would load twice. `CLAUDE.md` imports files with `@path` (relative to the importing file, for example `@README.md`), skipped inside code spans and fenced blocks. https://code.claude.com/docs/en/memory
  - Antigravity (app and CLI) reads both `AGENTS.md` and `GEMINI.md` in the workspace and parent folders up to the repo root, and combines them, so it reads `AGENTS.md` natively. https://antigravity.google/docs/rules/ and https://antigravity.google/docs/cli/gcli-migration/
  - Gemini CLI reads `GEMINI.md` by default; `context.fileName` sets the names it reads. It was replaced by Antigravity CLI for unpaid and Google One users on 2026-06-18. https://geminicli.com/docs/cli/gemini-md/
- The product page (`site/index.html`) and the README say Slipway works with Claude Code, Codex and Antigravity, and name `AGENTS.md` instead of `CLAUDE.md` (answer 7).
- Out of scope: Gemini CLI, `GEMINI.md`, per-project settings, agent presets, auto-detecting the agent, shipping skills or workflows per agent.

## Answers

1. b) Always write the block to `AGENTS.md`. Also create `CLAUDE.md` and `GEMINI.md` that only import it (`@AGENTS.md`) when they are missing. No per-project setting.
2. Antigravity reads `GEMINI.md` and has a CLI, so it runs in the built-in terminal like the other agents.
3. b) `AGENTS.md` is the default, including for existing projects.
4. a) Restore writes the block to `AGENTS.md` only. An old block in `CLAUDE.md` stays until the user deletes it; Slipway never deletes the user's text.
5. Change after planning (supersedes the `GEMINI.md` and file-creation parts of answer 1): Slipway never creates `CLAUDE.md` and only appends `@AGENTS.md` to an existing one without an import; it does not touch `GEMINI.md`. Gemini CLI is out of scope, with a README note on `context.fileName`. Restore commits `AGENTS.md`, and `CLAUDE.md` only when it exists.
6. Change after planning (supersedes answer 4): a Slipway block in an existing `CLAUDE.md` moves out. It is replaced in place, markers included, by an `@AGENTS.md` line, or only removed when `CLAUDE.md` already imports `AGENTS.md`. Text outside the markers is kept byte for byte. Applies in `add_instructions`, `replace_instructions` and Restore. Without a block, the append rule of answer 5 stays.
7. The product page `site/index.html` and the README get a short "Works with Claude Code, Codex and Antigravity" line near the tagline and lead; the page's "Create a feature" and "Agent instructions" items name `AGENTS.md`, and "Terminal per feature" gives `claude`, `codex` or Antigravity's CLI as examples. No new sections.

## User checks

- On macOS and Windows, in a feature's terminal, ask each agent what the backlog rules are; each one knows them:
  - `codex`;
  - `claude` in a feature without `CLAUDE.md` (reads `AGENTS.md` directly);
  - `claude` in a feature whose `CLAUDE.md` existed before and got `@AGENTS.md`, with and without an old Slipway block: the rules appear once.
  - Antigravity's CLI.
