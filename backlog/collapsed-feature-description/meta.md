# Collapsed feature description

The feature description should be collapsed by default, showing only 3-5 lines with collapse/expand button. The button and overall look of the collapsable description should match the app design.

## Plan

- No `meta.md` or phase file format change. The expanded state is saved in the app config, like the open phase.
- Collapsed: the feature description is cut at 4 lines with `-webkit-line-clamp`, like the cards' 3 lines, so inline code or a link is never split in the text.
- The toggle is a small borderless button under the description, with the app's chevron (pointing down when collapsed, up when expanded) and the text **Show more** / **Show less**, `aria-expanded` set.
- The toggle shows only when the collapsed description overflows; a `ResizeObserver` on the description rechecks it when the width changes.
- Expanded state is per feature and kept across restarts: `config.json` `views.<Project>.expanded`, a list of open feature names. A new feature starts collapsed. Like the saved phase, it is dropped once the feature is no longer open.
- Merged (Archive) features collapse the same way, but their expanded state is kept only until the app restarts: the Archive tab saves nothing but the project.
- The phase detail panel keeps its full description.
