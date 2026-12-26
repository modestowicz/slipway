# Edit project description

We need a way to edit project description. Right now it can only be added while creating a project, there is no way to edit it later.
## Decisions

- The project description is the whole `backlog/meta.md` in the project's main worktree (`<repos>/<project>`). Editing rewrites that file and commits only it, as `Update project description`. An uncommitted change there would block **Merge** (`has uncommitted changes`), so the edit must be committed.
- The commit names only `backlog/meta.md` (`git commit -- backlog/meta.md`), so it holds only the new text and no other staged change. An uncommitted change to `meta.md` made before the edit is overwritten by the new text.
- The description may be empty, as in **New project**. No commit when the text is unchanged.
- A new core function `set_project_description(repos, project, description)` in `crates/slipway-core/src/git.rs`, and a Tauri command `set_project_description` with `project, description`. It refuses a main worktree that is not on `main` or has a merge, cherry-pick or revert in progress, with the same messages as `merge_feature`. If the commit fails after the write, the error is `saved, but not committed: <git error>`.
- Desktop edits the description in **Preferences**: a `Description of <project>` textarea next to `Terminal command for <project>`, saved with the same **Save** button.
- Desktop only: the phone keeps showing the first line in its project list and cannot edit the description.
