# Migrate this repo's backlog

One-time data edit: add the name heading to every existing feature `meta.md` in this repo's `backlog/`.

- For each `backlog/<folder>/meta.md` (not `backlog/meta.md`, the project description), prepend `# <title_from_name(folder)>` and a blank line, keeping the rest byte for byte. Example: `backlog/add-merge-button/meta.md` starts with `# Add merge button`.
- Folders today: `add-merge-button`, `exclude-subagent-implementation-from-prompt`, `markdown-support`, `move-archive-tab-into-sidebar`, `move-main-bar-content-below-buttons`, `phase-details`, `proper-feature-name`, `system-buttons-in-app-header`. List the folder again when implementing, in case more were merged.
- Skip a file whose first line already starts with `# `.
- A shell loop is enough; no script is kept in the repo.
- Check: `git diff backlog/` adds only the two lines per file, and the app shows each merged feature with its title in the Archive.
