# Label on merge confirm button bug

Label on the merge confirm button (red one) is not visible. Probably font color issue?

## Decisions

- The red confirm button is the Remove dialog's submit (`primary danger`). Remove and Merge share the dialog from `openEndFeature` (`web/app.js`), whose form has the class `create merge`. The Merge submit is the blue `primary` button and its label shows.
- Cause: `button.danger { color: var(--danger); }` (`web/style.css`) has the same specificity as `button.primary { color: #fff; }` and comes later, so the label is red on red.
- Fix: set `color: #fff` in the `button.primary.danger` rule. The plain `.danger` buttons (Unpair) keep their red text.
