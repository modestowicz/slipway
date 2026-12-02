---
status: done
---
# Edit description and merge from the phone

The phone can create features but not edit their description or merge them. Add both, with the desktop's rules.

## Desktop (`src-tauri/src/phone.rs`)

- Allowlist in `Handler::call`:
  - `set_feature_description` → `set_feature_description(app, arg("project")?, arg("feature")?, arg("description")?)?`, returns `Value::Null`.
  - `merge_feature` → `merge_feature(app, arg("project")?, arg("feature")?)?`, returns `Value::Null`. It stops the feature's terminal, so a phone attached to it sees the exit.
- Import both from `crate`. Both already run in `spawn_blocking` on the server side.

## Shared (`web/shared.js`, `web/app.js`)

- Move `mergeBlocker(feature)` from `web/app.js` to `web/shared.js` (exported), and import it in both apps.

## Phone routes (`phone/route.js`)

- `#/projects/<p>/features/<f>/edit` → `{ view: 'edit', project, feature }`.
- `#/projects/<p>/features/<f>/merge` → `{ view: 'merge', project, feature }`.
- Not for archived features: those hashes fall back to the feature view, as `/terminal` does.
- Tests in `tests/phone/route.test.js` for both, and for the archive fallback.

## Phone API (`phone/api.js`)

- `setFeatureDescription(project, feature, description)` and `mergeFeature(project, feature)`.

## Phone screens (`phone/app.js`)

- Feature screen (open features only): an action row under the title with **Edit description** and **Merge**, next to **Terminal**. **Merge** is disabled with `mergeBlocker(feature)` as the visible hint below it when blocked.
- `renderEdit({ project, feature })`: like `renderNew`, a form with a textarea prefilled from `getFeature` (loaded once on entry; skeleton from phase 10 while loading), **Save** (primary). Empty description: form error. Desktop error: form error. Success: `go(featureHash(project, feature))`. Not rebuilt by change events (same `shownKey` guard as `new`), so typing is not lost.
- `renderMerge({ project, feature })`: confirmation screen: `Squash merge <title> into main as one commit and remove its worktree?`, the folder name, **Merge** (primary, danger tone) and **Cancel** (back to the feature). Re-checks `mergeBlocker` with fresh data and shows it instead of the button when blocked. On success `go(featureHash(project, feature, true))` (the archive). Errors (git's stderr) in the form; an error starting with `merged, but` also goes to the archive feature, with the error shown as the error banner.
- Closing a phone terminal is already handled by the route change.

## Tests and docs

- `npm run test:phone` for the routes. `cargo test` for the Rust change (it only adds match arms).
- Check by hand with a paired phone (or the browser on `127.0.0.1`) against the desktop app: edit, merge, merge blocked, merge with a dirty worktree (git error in the form).
- README Phone section: a phone can also edit descriptions and merge. CONTRIBUTING.md: the allowlist line (`A phone can call only …`) and the Phone app screens.
- README Security note: a paired phone can now merge features into `main`.

## Result

- `src-tauri/src/phone.rs`: `set_feature_description` and `merge_feature` join the phone allowlist.
- `mergeBlocker` moved to `web/shared.js`; the desktop and the phone import it.
- `phone/route.js`: `/edit` and `/merge` routes for open features; under `/archive/` they fall back to the feature view. Tests in `tests/phone/route.test.js`.
- `phone/api.js`: `setFeatureDescription` and `mergeFeature`.
- `phone/app.js`: the feature screen has an action row (**Terminal**, **Edit description**, **Merge**); a blocked **Merge** is disabled with the reason below. The Edit and Merge screens load the feature once (with a skeleton), are not rebuilt by change events or a lost connection, and show desktop and git errors in the form. Save refuses when the description changed on the desktop since the form loaded. Success replaces the history entry, so Back does not return to the form. A merge whose reply was lost says it may have finished.
- Found while checking by hand: the Projects top bar was lower than the others (the logo slot is now 44 px), and skeletons showed folder and file names before the titles (titles seen in loaded data are now remembered; an unknown title shows a skeleton bar).
- README and CONTRIBUTING updated (phone abilities, allowlist, security note, phone screens).
- `cargo test`, `npm run test:phone` and `npm run test:ui` pass. Checked by hand in Chromium against a mocked `api.js`, not against the desktop over the relay.

## Review

| Reported | Fixed |
|---|---|
| A failed form load reset `shownKey`, so each change event reloaded the form (flicker, scroll to top) | Yes: the key stays; leaving and coming back retries |
| A merge or save error is lost when the user left the form before the reply | Yes: shown in the error banner when the form is gone |
| Edit saves over a description changed on the desktop meanwhile | Yes: Save re-reads the feature and refuses on a mismatch |
| Merge screen's blocker is checked only on entry | No: the backend checks again and refuses |
| After Save or Merge, Back returns to the form | Yes: `location.replace` for both exits |
| A merge whose reply was lost shows only the transport error | Yes: adds that the merge may have finished, check the archive |
| A phone merge leaves the desktop's dead terminal in memory | No: no wrong behavior (a merged name cannot be reused); desktop-side concern |
| `startsWith('merged, but')` depends on the backend's wording | No: same coupling as the desktop |
| `.primary.danger:active` repeats the base red | No: needed to keep red over `.primary:active`'s gradient; `brightness` still gives feedback |
| Form screens repeat `load()`'s skeleton and error paths | No: they load once by design, unlike data screens |
