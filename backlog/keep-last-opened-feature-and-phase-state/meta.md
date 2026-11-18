# Keep last opened feature and phase state

For each project, last seen feature should be stored, so that it is open by default when the project is opened.

For each feature, if the phase panel is opened, it should be also stored, so that the same phase is opened by default when the feature is focused next time.

These values should be cleared when project is moved to archive.

## Decisions

- "Moved to archive" means a feature is merged (Archive tab); projects are never archived. Its stored phase is cleared, and the project's last feature too if it was that feature.
- Stored in the app's `config.json` (next to `terminal_commands`), not `localStorage`: same place as the other per-project settings, and the UI tests already isolate it with `XDG_CONFIG_HOME`.
- Only the Backlog tab is remembered. Opening a merged feature or a phase in the Archive tab stores nothing.
- Clearing happens when `list_features` sees stored names that are no longer open features. This covers merges from the app and merges or worktree removals done outside it (an agent merging on the Mac).
- The last project is not stored: the app still opens the first project when the URL has none.
- A stored phase opens only when its feature gets focus, not on every refresh, so a refresh after the user closes the panel does not race the config write.
