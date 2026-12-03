---
status: done
---
# GitHub description and topics

Set the description and topics of `modestowicz/slipway` on GitHub.

## Description

```
A desktop kanban board for AI coding agents working in git worktrees. Each feature's plan is a set of markdown phase files; Slipway shows their progress live, runs the agent in a built-in terminal, lets you follow it from your phone, and squash-merges finished features into main.
```

Under 350 characters. Every claim matches the README: the board, phase files, built-in terminal, phone control and squash merge.

## Topics

`kanban`, `kanban-board`, `ai-agents`, `coding-agent`, `claude-code`, `git`, `git-worktree`, `markdown`, `desktop-app`, `developer-tools`, `project-management`, `tauri`, `tauri-v2`, `rust`

## Steps

1. Check the description is at most 350 characters and every topic matches `^[a-z0-9][a-z0-9-]{0,49}$`.
2. Ask the user to run this on the Mac (the container has no `gh`):

   ```sh
   gh repo edit modestowicz/slipway \
     --description "A desktop kanban board for AI coding agents working in git worktrees. Each feature's plan is a set of markdown phase files; Slipway shows their progress live, runs the agent in a built-in terminal, lets you follow it from your phone, and squash-merges finished features into main." \
     --add-topic kanban,kanban-board,ai-agents,coding-agent,claude-code,git,git-worktree,markdown,desktop-app,developer-tools,project-management,tauri,tauri-v2,rust
   ```

3. Ask the user for the output of `gh repo view modestowicz/slipway --json description,repositoryTopics` and check it matches this file.

No code changes, so no tests and no code review: the review step covers only this text.

## Result

- Description: 280 characters. Every topic matches `^[a-z0-9][a-z0-9-]{0,49}$`.
- Every claim in the description matches the README.
- The user ran the `gh repo edit` command on the Mac. `gh repo view` shows the exact description and the 14 topics.

## Review

| Reported | Fixed |
|---|---|
| The "no code review" line conflicts with the CLAUDE.md review step and is unclear | No: a reviewer agent did review this text, which is what the line says |
