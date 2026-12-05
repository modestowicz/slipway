# Restore default agent workflow

Currently we have an option in settings to edit the CLAUDE.md content and optionally apply it to all features in all projects.

This should be removed carefully, without leaving any dead code.

Instead, the default CLAUDE.md and agents definitions should be always used. In case user edits the agent files and/or CLAUDE.md, there should be a button in settings saying something like „Restore agent workflow settings in <project name>”. Clicking this button would restore the default CLAUDE.md Slipway part and slipway agent definitions in all of the project features.

## Decisions

- The instructions are no longer editable: Preferences loses the **Instructions** tab and its tab switch, so the **General** tab goes too: the dialog shows its fields directly, with no tabs, `config.json` loses `instructions` (an old key is ignored and dropped on the next config write), and the `get_instructions` / `set_instructions` commands, `check_instructions` and the `instructions` parameter of `create_feature` go. `DEFAULT_INSTRUCTIONS` becomes `INSTRUCTIONS`.
- Preferences gets a **Restore agent workflow settings in <project>** button, shown only when a project is open, like the terminal command field. It acts at once, apart from **Save**, with no confirmation step.
- Restore covers every open feature of the open project: it replaces the `CLAUDE.md` Slipway block with the default (adding it if missing) and writes all five `slipway-*` agent files, overwriting edited ones. Other agent files, the project's main worktree and merged features are left alone.
- Restore commits its changes in each feature: `git commit -m "Restore Slipway agent workflow" -- <paths>`, with only the restored paths, so the user's other changes, staged or not, stay out of the commit. No commit when nothing changed. A failed commit (hook, `index.lock` held by a running agent, a merge in progress) is reported per feature; the restored files stay on disk.
- A symlinked `CLAUDE.md` or agent file stays a link: its target is rewritten, only when its real path is inside the feature's worktree. A link outside it (a linked `.claude/agents` folder included) or a broken link is refused with a per-feature error, also when adding the files to a new feature. Files already equal to the default are not rewritten.
- A restored path that had uncommitted changes before the restore (untracked included) is restored on disk but left out of the commit, and reported per feature. No stash: the stash list is shared by all worktrees.
- New features and **Edit description** keep adding only what is missing, as today.

