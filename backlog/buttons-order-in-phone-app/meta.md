# Buttons order in phone app

Terminal is the main button in the phase view in phone app. Therefore it should be first, stretched to the full mobile screen width. Currently it is remove that does this. All three other buttons should go below terminal, in one row. Named: edit, merge, remove. Consider adding icons or replacing text with icons (but I’m not sure if it would be informative enough).

## Decisions

- The buttons are on the phone app's open feature screen (`actions()` in `phone/app.js`), above the phases.
- Row 1: **Terminal**, full width (only when the project has a terminal command, as now).
- Row 2: **Edit**, **Merge**, **Remove**, in that order, equal width, one row. The **Edit description** label becomes **Edit**; the edit screen's title stays "Edit description".
- Text only, no icons: clearer meaning, and three short labels fit at 320 px.
- No terminal command: only row 2 shows. A blocked Merge keeps its reason below row 2.
- Phone app only; the desktop app does not change.
