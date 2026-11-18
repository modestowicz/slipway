# Move archive tab into sidebar

Archive now is shown as a tab next to Board, for each feature, which doesn’t make much sense.

I think it should have a different form. Two tabs on top of the left sidebar. One is Backlog (active by default) one is Archive. Each one shows a list of features below (just as it is right now for active features). For each one the panel on the right shows the board, with the content of meta.md and phases. The difference is that for Archive the Edit description button is not shown and there is only one column (Done) with phases stacked there. Each phase can be also opened, just as it is right now for active features.

## Plan

Decisions:

- Frontend only (`web/`, UI tests, README). `get_archive` already returns each merged feature's name, description, path (main worktree), error and phases with `updated_at`; no backend change.
- Sidebar tabs **Backlog** and **Archive** replace the `.tabs` nav above the board. The sidebar shows on both tabs.
- Backlog tab: as now, the **New feature** button and the open features with their worktree paths. Archive tab: no button; the merged features, each with its phase count instead of a path (the path is main's, the same for all).
- Routes: `#/projects/<p>/features/<f>` (Backlog) and new `#/projects/<p>/archive/<f>` (Archive). `#/projects/<p>/archive` still works and selects the first merged feature, as `#/projects/<p>` does for open ones; **Merge** still lands there.
- Archived feature view: same head (name, error icon, path, markdown description), without **Edit description**, **Merge** and the Backlog/Terminal switch. One **Done** column holds all phases in order; the cards open the same details panel, with status **Done**.
- The old `<details>` archive list and its styles go.
