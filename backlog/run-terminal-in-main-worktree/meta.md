# Run terminal in main worktree

I would need a way to run terminal in main worktree. The purpose is to check something quickly, discuss some feature unrelated subject with the agent etc. It should have a good UX, nicely composed into the existing UI. It should also let the agent know (probably with CLAUDE.md update), that the slipway workflow should not be followed on that main worktree.

## Decisions

- **Entry point**: the sidebar's **Backlog** tab gets a fixed **Main worktree** item above **New feature**, styled like a feature item: terminal icon in place of the status dot, `Main worktree` as its name, the project's path below. It opens route `#/projects/<project>/main`.
- **Main view**: no board and no Backlog/Terminal switch, since main has no feature. The main bar shows the title `Main worktree`; the content shows the path and the terminal. Opening the view starts the process if none runs. After an exit, a **Restart** button in the main bar starts a new process.
- **Command**: the project's own terminal command from Preferences. Without one, the view shows the same **Set terminal command** screen as a feature.
- **Process**: one per project, kept running across views and project switches like a feature's, stopped when Slipway quits. Merging or removing a feature does not touch it.
- **Backend key**: the main terminal is the feature `""` (empty name) in the existing terminal commands and `Terminals` map. `valid_name` refuses `""`, so it never collides with a feature. `terminal::attach` resolves `""` to the project's path. No new commands.
- **Phone**: out of scope. Phone terminal requests with feature `""` are refused, so the phone gets no undocumented terminal.
- **Saved view**: the main view is not saved as the project's last feature; a reload keeps it through the URL hash.
- **Agent instructions**: the default `CLAUDE.md` block (`INSTRUCTIONS`) gets a rule that on branch `main`, the project's main worktree, there is no feature: the agent does not follow the backlog workflow or any feature workflow from the user's own instructions, and does not create or edit backlog files unless asked. The block is not feature-specific and reaches `main` with each merge, so the rule lands in main's `CLAUDE.md` with no write to main by Slipway.
- **Main's existing `CLAUDE.md`**: not updated by Slipway. It gets the new rule with the next feature merge; Restore agent workflow settings still leaves main alone.
- **Review correction**: a `main` that already has an older block keeps it through merges, since `add_instructions` adds the block only once and new features copy main's. The README tells users to run Restore agent workflow settings, then merge a feature. The rule names the project's main worktree (where `.git` is a folder), whatever branch it has checked out, not only branch `main`.

## User checks

- On macOS, open **Main worktree** in a project whose main `CLAUDE.md` has the new block, run `claude`, and ask it to plan a feature: it says the Slipway workflow does not apply on `main` and writes no backlog files.
- On Windows, the main terminal runs the command through `cmd /c` in the project folder.
