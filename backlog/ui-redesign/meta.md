# UI redesign

We need to improve the design of the app. It looks bland and old-fashioned. I will put some nice examples in examples folder in the repo. They should be used as inspiration.

1. Keep sidebar layout
2. Better arrange the logo position as now on Mac Os it „blends” with system buttons and the space on the right side of system buttons is empty. Not sure how it looks on Linux/Windows, but my guess is that the icon is really small there.
3. Buttons, inputs, they now look like they come from Bootstrap 2.0
4. Active color (purple-ish) does not match well the icon background one.
5. New design should be consistent with the icon.
6. Before starting implementation of the UI redesign, we would need 3 images presenting how the app (feature view) would look like on Mac, Windows and Linux, to be put into examples folder for approval.
7. Repos folder and Instructions should go into separate, Preferences modal, opened by the button.
8. Position of project dropdown, terminal command input and New project button should be rethought.

## Decisions

- Inspiration: `examples/example1.png` and `example2.jpeg`. Full-height sidebar with the window buttons and brand at its top, rounded cards on a tinted surface, filled controls without heavy borders.
- Colors come from the icon. Accent: the icon's background gradient (`#6a6ef5` to `#4a4ed8`), on primary buttons and the selected feature. The dark theme's surfaces are tints of the icon's navy (`#100f4a`, `#26278a`; the mockup uses `#0e0e24` to `#25255a`) instead of neutral grey, and accent text on dark is a lighter `#9497ff` for contrast. Phase colors stay as they are (they already match the icon's cards).
- Both themes stay, following the system setting. The mockups show dark on macOS and Linux, light on Windows, so both get approved.
- The separate header row goes away. The sidebar runs the full window height; the main area's top row is the title bar and holds the feature title and the Backlog / Terminal switch, plus the window buttons on Windows and Linux.
- Logo: on macOS, the traffic lights sit at the sidebar's top left and the logo with the "Slipway" name goes in its own row below them. On Windows and Linux, the logo (28px) and the name sit in the sidebar's top row.
- Project dropdown: at the top of the sidebar, under the brand, as a full-width native `<select>` styled as a card. **New project** is a `+` icon button next to it. A native select keeps keyboard and screen-reader support for free.
- Terminal command: moves into Preferences, as a per-project field for the current project. The **Terminal** switch shows on every open feature; without a command, the terminal view shows a short message and a button that opens Preferences.
- Preferences: a modal opened by a sliders icon button at the right end of the sidebar's top row (right of the traffic lights on macOS, right of the brand elsewhere), and by Cmd+, / Ctrl+,. Two tabs: **General** (repos folder with a **Change** button, terminal command of the current project) and **Instructions** (the current instructions form).
- The mockups are built as a static HTML prototype (`examples/mockup.html`) and rendered with WebKitGTK's `MiniBrowser` on display `:99` by `examples/render.sh`. The prototype's CSS is the starting point for the real stylesheet.
- Phase `20-approval` starts `blocked`: implementation stops after the mockups until the user approves them and marks it `done`.
