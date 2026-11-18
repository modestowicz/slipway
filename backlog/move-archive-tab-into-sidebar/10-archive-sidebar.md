---
status: done
---
# Archive in the sidebar

Backlog and Archive tabs in the sidebar; an archived feature opens as a read-only one-column board.

- `web/app.js`:
  - `archiveHash(project, feature)`: `#/projects/<p>/archive/<f>` with a feature, `#/projects/<p>/archive` without.
  - `load()`: hash regex also takes `/archive/<f>`. On the archive tab, `next.feature` = the archived feature named in the hash (same project only) or the first one, from `next.archive`; the hash is rewritten to `archiveHash(project, feature)`. `state.feature` then holds an archived feature on the archive tab.
  - `renderSidebar()`: shown whenever there is a project. On top a `nav.sidebar-tabs` with two links, **Backlog** (`projectHash`) and **Archive** (`archiveHash(project)`), `selected` by `state.tab`. Backlog tab: the current `.sidebar-head` (Features, **New feature**) and list. Archive tab: the list of `state.archive`, links to `archiveHash(project, f.name)`, `<small>` with the phase count, `selected` for `state.feature`.
  - `renderMain()`: drop the `.tabs` nav; render `renderBoard()` for both tabs.
  - `renderBoard()`: empty text `No merged features yet.` on the archive tab. Archived: no view switch, no `.feature-actions`, no terminal. Columns: `['done']` on the archive tab, `STATUSES` otherwise, used for `at`, `--shift` and the column loop, so the panel math works with one column.
  - `columnOf(phase)`: on the archive tab every phase goes in Done, an invalid one too, with its error icon (archived phases have no `status`, and there is no Blocked column): `columnOf = p => state.tab === 'archive' ? 'done' : p.error ? 'blocked' : p.status`.
  - `openPhase` key: prefix the archive key (for example `archive:<project>/<feature>`) so an open and an archived feature of the same name do not share the open panel. `featureKey` for terminals stays as is.
  - `renderArchive()`: delete.
- `web/style.css`: `.sidebar-tabs` (reuse the `.tabs` look: two equal links, accent underline on `selected`), then delete `.tabs` and `.archive`/`.archived` rules. Check that the one-column board has a sensible width (a single column may stretch over the whole main area: cap it, for example `max-width` on `.board-view` when it has one column, via a class such as `.board-view.single`). Check that the details panel still opens and closes with the slide.
- `tests/ui/app.test.js`:
  - Rewrite `archive tab lists merged features...`: click the sidebar **Archive** tab; hash `#/projects/Example/archive/old-feature`; sidebar lists `old-feature`; main has one column `.column.done` with cards `First`, `Second` in order; no `#edit-description`, `#merge-feature`, `#new-feature`; the sidebar is shown.
  - New: a card in the archive opens the details panel with status `Done`, and the chevron closes it.
  - New: the **Backlog** tab goes back to the open feature; `#/projects/Example/archive/missing` falls back to the first merged feature.
  - `Merge merges into main...`: assert on the sidebar list and the board instead of `.archived summary`.
  - `an unknown project in the hash falls back...`: keep, hash expectation `#/projects/Example/archive/old-feature`.
  - Search the file for `.tabs` and `.archived` and update every use.
- README: replace the "two tabs" sentence in the app section (sidebar tabs, the archived feature's one-column read-only board), the folder-layout comment "shown in the Archive tab" (still true, now a sidebar tab), the routes line (add `#/projects/<name>/archive/<name>`), and `web/app.js` in the project layout if "archive" wording changes.
- Run `npm run test:ui`. Look at both tabs in `npm run tauri dev` with a screenshot.

## Result

- `web/app.js`: `archiveHash(project, feature)`; `load()` parses `#/projects/<p>/archive/<f>` and selects the named merged feature (same project only) or the first, into `state.feature`. `renderSidebar()` is shown for every project, with `nav.sidebar-tabs` (**Backlog**, **Archive**); Backlog has **New feature** and the open features with paths, Archive the merged features with their phase count. The `.tabs` nav and `renderArchive()` are gone: `renderMain()` always renders `renderBoard()`. On the archive tab the board has no view switch, no `.feature-actions` and no terminal, and `columns()` is `['done']`, so `columnOf()` puts every phase in Done (an invalid one with its error icon). `phaseKey()` (`<tab>:<project>/<feature>`) keys the open details panel. **Merge** lands on `#/projects/<p>/archive/<feature>`. Focus on a sidebar link is restored after a render.
- `web/style.css`: `.sidebar-tabs`; `.board` and the panel's `clip-path` use `--cols` (4 or 1) instead of a fixed 4; `.board-view.single` caps the one-column board at 900px. Removed `.tabs`, the archive list and `.phases` styles.
- UI tests: the Archive tab (sidebar list with phase count, one Done column with a `todo` phase in it, no edit/merge/new/terminal buttons), an archived phase's details with status Done, the unknown archived feature fallback and the Backlog tab, and Merge landing on the merged feature when another merged feature sorts first. `npm run test:ui`: 36 pass.
- README: sidebar tabs, the merged feature's read-only board, routes, Terminal buttons only for open features, project layout line.
- Checked in `npm run tauri dev` on a temp project: both tabs and the details panel.

## Review

| Reported | Fixed |
|---|---|
| Merge goes to `#/projects/<p>/archive`, which selects the first merged feature, not the one just merged | Yes: goes to `archiveHash(project, feature)`; the test adds an earlier merged feature |
| README: "the first open or merged feature" is wrong per route | Yes |
| Focus on a sidebar link is lost when the sidebar is rebuilt | Yes: restored by `href` |
| A merged feature's head shows a removed worktree's path | No: for a merged feature `path` is the main worktree, which holds its `backlog/` |
| An archived phase with an error goes in Done | No: planned; there is no Blocked column, and the error icon shows |
| A trailing slash in the hash does not match the routes | No: as before this change, and the app writes no such hash |
| README: Terminal buttons are also hidden on merged features | Yes |
