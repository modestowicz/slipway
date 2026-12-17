---
status: done
---
# Docs

Bring the docs in line with the workflow-agnostic instructions of 0.4.0.

- `README.md`:
  - Typical flow, step 3: the agent implements the plan following your own workflow and keeps each phase's status current, so it moves across the board.
  - "Agent instructions": list what the block tells the agent now: where the feature's backlog files are and their format; the four statuses and keeping them current; writing a phase's result under `## Result` and the reason it is blocked under `## Blocked`; where a plan lives (`meta.md` and phase files). Say that how phases are implemented, reviewed and committed is left to your own instructions (your global `CLAUDE.md`, a skill), and drop the security phase and `WARNING:` bullet.
- `site/index.html`: the "Agent instructions" card says the instructions cover the backlog format, statuses and where the plan lives, and that the workflow stays yours. Step "The agent implements" no longer implies a fixed workflow.
- `CLAUDE.md` (this repo): replace the text between `<!-- slipway -->` and `<!-- /slipway -->` with the current `INSTRUCTIONS`.

## Done when

- `grep -niE "security phase|WARNING:|get a review" README.md site/index.html` prints nothing.
- The `CLAUDE.md` block equals `INSTRUCTIONS` from `crates/slipway-core/src/write.rs` (compared with a script).
- `site/index.html` opened in Chrome shows the "How it works" and "Features" sections with the new text and no layout break (screenshot).

## Result

Hand-off: changed `README.md` (typical flow step 3, "Agent instructions" section), `site/index.html` ("The agent implements" step, "Agent instructions" card) and this repo's `CLAUDE.md` (Slipway block replaced with the current `INSTRUCTIONS`, text outside the markers kept). No code changed.

- `grep -niE "security phase|WARNING:|get a review" README.md site/index.html`: no output. Passed.
- `CLAUDE.md` block equals `INSTRUCTIONS` (Python comparison): `True`. Passed.
- `site/index.html` in Chrome: "How it works" and "Features" show the new text, layout intact (screenshots). Passed.
