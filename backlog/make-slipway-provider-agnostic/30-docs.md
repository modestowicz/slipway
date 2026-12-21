---
status: done
---
# Docs

Make the docs agent-neutral.

- `README.md`:
  - Intro names Claude Code, Codex and Antigravity as examples, with a short line near the tagline: `Works with Claude Code, Codex and Antigravity`.
  - Flow step 1: the instructions go to `AGENTS.md`; an existing `CLAUDE.md` gets an `@AGENTS.md` import.
  - Getting started step 3 gives `claude`, `codex` or Antigravity's CLI.
  - **Agent instructions**: the block in `AGENTS.md`; `CLAUDE.md` is never created (Claude Code reads `AGENTS.md` without one), in an existing one an old Slipway block is replaced by `@AGENTS.md` (or only removed when it already imports `AGENTS.md`), otherwise `@AGENTS.md` is appended once; text outside the block is kept and a link to `AGENTS.md` is skipped; Codex and Antigravity read `AGENTS.md` directly; one line: Gemini CLI users set `context.fileName` to `["AGENTS.md", "GEMINI.md"]` in their settings. "your global `CLAUDE.md` or a skill" becomes "your agent's own global instructions or skills".
  - Preferences, git commands (Restore commits `AGENTS.md`, and `CLAUDE.md` when it exists) and New feature lines follow.
- `site/index.html` (keep its style and sections):
  - After the `tagline` (line ~33), a short line in the same style as the lead: `Works with Claude Code, Codex and Antigravity.`
  - "Create a feature": `CLAUDE.md` becomes `AGENTS.md`.
  - "Agent instructions": `CLAUDE.md` becomes `AGENTS.md`.
  - "Terminal per feature": examples `claude`, `codex` or Antigravity's CLI.
- `CONTRIBUTING.md`: crate map line (`AGENTS.md` instructions and `CLAUDE.md` import), the Instructions block section (files, import and block-move rules, symlink rules, errors joined with `; `), the config example's terminal command, and the `create_feature`, `set_feature_description` and `restore_workflow` rows.

## Done when

- `grep -n "CLAUDE.md" README.md CONTRIBUTING.md` lists only places about the import or the moved block.
- `grep -n "CLAUDE.md" site/index.html` finds nothing; `grep -n "AGENTS.md\|Works with Claude Code, Codex and Antigravity\|codex" site/index.html` finds the two items, the new line and the terminal example; `grep -n "Works with Claude Code, Codex and Antigravity" README.md` finds the line.
- With `web-browser` running, open `file://$PWD/site/index.html` in Chrome over CDP (`patchright`), take a full-page screenshot to the scratchpad and inspect it: the new line sits under the tagline in the page's style, and the three items read correctly.
- `grep -n "GEMINI.md" README.md CONTRIBUTING.md` lists only the `context.fileName` line.
- The Restore and New feature descriptions in README and CONTRIBUTING name `AGENTS.md` and the conditional `CLAUDE.md`.

## Result

Hand-off:
- `README.md`: a "Works with Claude Code, Codex and Antigravity." line under the tagline; the intro, flow step 1, Getting started (`claude`, `codex` or `agy`), Preferences (Restore), main worktree, **Agent instructions** (`AGENTS.md`, the `CLAUDE.md` import and block-move rules, the Gemini CLI `context.fileName` line) and git commands sections name `AGENTS.md` and the conditional `CLAUDE.md`.
- `CONTRIBUTING.md`: crate map line, the Instructions block section (`add_claude_import`, block move, symlink rules, errors joined with `; `), config example (`codex`), and the `create_feature`, `set_feature_description` and `restore_workflow` rows.
- `site/index.html`: the same line under the tagline, in the `lead` style; "Create a feature" and "Agent instructions" name `AGENTS.md`; "Terminal per feature" gives `claude`, `codex` or `agy`.

Checks:
- `grep -n "CLAUDE.md" README.md CONTRIBUTING.md` lists only places about the import or the moved block: passed.
- `grep -n "CLAUDE.md" site/index.html` finds nothing, and the `AGENTS.md`/line/`codex` grep finds the two items, the new line and the terminal example; the README grep finds the line: passed.
- Screenshot of `file://…/site/index.html` in Chrome over CDP (patchright): the new line sits under the tagline in the lead's style, and the "Terminal per feature" and "Agent instructions" items read correctly: passed. The logo images are broken under `file://` because `web/icon.svg` is resolved next to `site/`; this predates the change.
- `grep -n "GEMINI.md" README.md CONTRIBUTING.md` lists only the `context.fileName` line: passed.
- The Restore and New feature descriptions in README and CONTRIBUTING name `AGENTS.md` and the conditional `CLAUDE.md`: passed.
