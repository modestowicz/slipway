# New design for phone app

The phone app design should be adjusted:
- it should be decided whether the logo should be present in each page or none. Right now it is only visible on the main projects page.
- switching between the tabs takes a lot of time, especially when you’re switching to project archive. The tab is jot responsive then. We need immediate switch to the new tab and its content being load with loader or skeleton
- back buttons should have nicer, less Wordpress breadcrumbs look
- some splash screen for the time the app is loading at cold start maybe?
- possibility to edit description and merge

## Decisions

- Logo: only on the Projects page, in the leading slot of the same top bar every page uses (where other pages have the back button). No separate brand row.
- Back button: a 44 px round button with a chevron icon, at the left of a sticky top bar, on the same row as the page title. The parent's name is only its accessible label (`Back to <parent>`).
- Terminal screen: no `Terminal` title; the top bar shows the back button and the feature's name.
- Tab switching: a new route renders at once, with its top bar, its tabs (new tab selected) and a skeleton of its content; the data replaces the skeleton when it arrives.
- Splash: inline in `index.html`, so it shows before any script or the WASM loads: centered icon, "Slipway" and a status line. Removed once the first connect attempt ends or the setup screen shows.
- Edit description and merge from the phone: `set_feature_description` and `merge_feature` join the phone allowlist. Each gets its own screen (route), like **New feature**, so desktop and git errors show in a form.

WARNING: a paired phone can now call `set_feature_description` (writes `meta.md`) and `merge_feature` (squash merges into `main` and removes the worktree) in the repos folder on the host. Both are existing desktop commands with the same checks; no new dependencies, scripts or network access.
