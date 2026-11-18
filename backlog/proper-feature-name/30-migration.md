---
status: done
---
# Migrate this repo's backlog

One-time data edit: add the name heading to every existing feature `meta.md` in this repo's `backlog/`.

- For each `backlog/<folder>/meta.md` (not `backlog/meta.md`, the project description), prepend `# <title_from_name(folder)>` and a blank line, keeping the rest byte for byte. Example: `backlog/add-merge-button/meta.md` starts with `# Add merge button`.
- Folders today: `add-merge-button`, `exclude-subagent-implementation-from-prompt`, `markdown-support`, `move-archive-tab-into-sidebar`, `move-main-bar-content-below-buttons`, `phase-details`, `proper-feature-name`, `system-buttons-in-app-header`. List the folder again when implementing, in case more were merged.
- Skip a file whose first line already starts with `# `.
- A shell loop is enough; no script is kept in the repo.
- Check: `git diff backlog/` adds only the two lines per file, and the app shows each merged feature with its title in the Archive.

## Result

- Prepended `# <title_from_name(folder)>` and a blank line to the `meta.md` of all 8 feature folders in `backlog/` (the same 8 as listed above; none had a heading or CRLF line endings). `backlog/meta.md` is unchanged. Done with a shell loop; no script kept.
- `git diff --numstat backlog/` shows 2 added and 0 removed lines per `meta.md`, and the added lines are only the headings and blank lines.
- The first line of every feature `meta.md` is now its `# ` heading (`head -1`), and each file equals its `HEAD` version with the heading and blank line prepended (byte comparison, done in the review).
- Checked in `npm run tauri dev` on a copy of this backlog as a project's main checkout: the Archive lists every feature by its title (`Add merge button` to `System buttons in app header`). The fallback would show the same titles, so this only checks the headings parse.

## Review

| Reported | Fixed |
|---|---|
| The Archive check proves nothing: the folder-name fallback gives the same titles | Yes: the result now names the first-line and byte-for-byte checks |
| The migration is redundant and rewrites archived features' `meta.md` | No: the plan asks for it, so every `meta.md` has the heading the instructions now require |
| The heading above the reference description in this feature's `meta.md` breaks "keep the description unchanged" | No: the description is unchanged byte for byte; the rule now keeps the heading too |
