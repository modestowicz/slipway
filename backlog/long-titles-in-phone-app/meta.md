# Long titles in phone app

Long titles (feature, phase etc.) in the phone app main bar should be handled with ellipsis, not wrapped, as of they’re wrapped they make the main bar higher.

## Decisions

- One line with an ellipsis for every top bar title (`.top h1` in `phone/style.css`), replacing the 2-line clamp. The bar keeps one height on every screen.
- CSS only: no JS change, no tooltip. The full title stays readable in the lists that link to the screen (project, feature and phase cards wrap).
