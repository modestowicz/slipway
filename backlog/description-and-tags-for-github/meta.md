# Description and tags for Github

Create description and tags for GitHub page

## Decisions

- The description and topics are GitHub repository settings (the "About" box), not files in the repo. Nothing is added to the repo: the plan's phase holds the exact text.
- The agent's container has no `gh` and must not change GitHub settings itself. The user applies them on the Mac with one `gh repo edit` command from the phase file (or in the GitHub web UI: repo page, gear icon next to "About").
- The description starts with the README tagline ("A desktop kanban board for AI coding agents working in git worktrees.") so the GitHub page and the README say the same thing, and adds what the app does. GitHub allows 350 characters.
- 14 topics, all lowercase with hyphens (GitHub's format, at most 20 topics, 50 characters each). They cover what the app is (kanban, desktop app, developer tools), who it is for (AI coding agents, Claude Code) and what it is built with (Tauri, Rust).
- No website URL: there are no releases or a project page yet.
- README, CONTRIBUTING and `package.json` stay unchanged.
