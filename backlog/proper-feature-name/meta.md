# Proper feature name

Right now user needs to provide dash separated name when creating the feature and the feature name is stored only as a folder name in backlog.

The user should be able to provide normal, space separated name (100 character limit) that would be in real time converted into suffix in Worktree field in feature creation modal.

This feature name should also be stored, most probably inside meta.md and displayed in the sidebar as feature name (both active and archived).

The update should also include one time migration (update) of the existing backlog data on the worktree branch, so that it includes the name. The name should be converted from the current dash separated form using simple rule - starts with capital letter, dashes replaced by spaces.

## Plan

Decisions:

- The name is stored as a `# Name` heading on the first line of the feature's `meta.md`, then a blank line, then the description, the same way a phase file stores its name. The folder and branch name stays the identifier in routes, commands and terminals; the new name is display only and is called `title` in code and the API.
- A `meta.md` without a `# ` heading on its first line is still valid: its title is derived from the folder name (first letter uppercased, dashes replaced by spaces) and the whole file is the description. So other projects and old archives work without migration, and the migration in this repo is a data edit, not app code.
- The new feature form takes the name as free text (required, at most 100 characters, one line). The **Worktree** field shows the path with the derived suffix, updated on every keystroke; the suffix is not editable. Rule: drop accents (NFKD), lowercase, each run of characters other than `a-z0-9` becomes `-`, trim `-` at both ends. A name with no letter or digit left is refused in the form. Git refuses an existing branch or folder, as now.
- The new project form is unchanged: a project name is still the folder name.
- **Edit description** edits the description only and keeps the title. Renaming a feature is out of scope.
- The title shows in the sidebar (Backlog and Archive), the feature head, and the Edit and Merge dialogs. The sidebar and head keep the worktree path or phase count under it.
- The default `CLAUDE.md` instructions say that `meta.md` starts with the `# Name` heading and that the agent keeps it. Instructions edited in the app keep their saved text; the user applies the new default by hand.
