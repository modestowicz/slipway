# Keep last opened feature and phase state

For each project, last seen feature should be stored, so that it is open by default when the project is opened.

For each feature, if the phase panel is opened, it should be also stored, so that the same phase is opened by default when the feature is focused next time.

When the Slipway app starts, the last opened project should be open by default.

These values should be cleared when a feature is moved to archive (it is completed).

## Decisions

- A feature moved to the archive (merged) loses its stored phase, and the project's last feature too if it was that feature. The last project is never cleared by a merge; a missing one falls back to the first project.
- Stored in the app's `config.json` (next to `terminal_commands`), not `localStorage`: same place as the other per-project settings, and the UI tests already isolate it with `XDG_CONFIG_HOME`.
- Feature and phase are remembered only on the Backlog tab. Opening a merged feature or a phase in the Archive tab stores nothing.
- Clearing happens when `list_features` sees stored names that are no longer open features. This covers merges from the app and merges or worktree removals done outside it (an agent merging on the Mac).
- The last project is the one the app opens on start, when the URL has no project. It is stored whenever the shown project changes, also from the Archive tab.
- A stored phase opens only when its feature gets focus, not on every refresh, so a refresh after the user closes the panel does not race the config write.
