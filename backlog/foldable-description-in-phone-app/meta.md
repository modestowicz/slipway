# Foldable description in phone app

The feature description should be foldable in phone app, the same way it is in the desktop app.

## Decisions

- Same look and behavior as the desktop: the description is cut at 4 lines with `-webkit-line-clamp`, with a borderless **Show more** / **Show less** button and a chevron under it, `aria-expanded` set, shown only when the collapsed text overflows.
- The phone ignores the desktop's saved expanded state (`description_expanded` from `get_feature`): every feature opens collapsed on the phone. A toggle on the phone is kept in memory until the app reloads, so a `change` re-render or a trip to a phase and back keeps it. Nothing is sent to the desktop and no command is added to the phone allowlist.
- The open (Backlog) and the merged (Archive) feature screens both fold, each with its own state.
- The toggle code moves from `web/app.js` into `web/shared.js` so the desktop and the phone use one function. The desktop keeps its saving.
- Phase cards and the phase screen are unchanged.
