# Update docs

Slipway became agent workflow agnostic in 0.4.0, but the docs didn’t follow. The github.io static page, README.md and probably some other files still mention agent instructions that tell agent to for example create security review phase. We need to identify the inconsistencies and fix them.

## Decisions

- Stale mentions found: `README.md` (typical flow step 3, the "Agent instructions" section), `site/index.html` (the "Agent instructions" feature card), and this repo's own `CLAUDE.md`, whose Slipway block is still the pre-0.4.0 default with planning, implementing and security phase rules.
- The docs describe what the block holds now: the backlog location and format, statuses, `## Result` and `## Blocked`, and where a plan lives. How phases are implemented, reviewed and committed is left to the user's own instructions.
- This repo's `CLAUDE.md` block is replaced with the current default (`INSTRUCTIONS` in `crates/slipway-core/src/write.rs`), as **Restore agent workflow settings** would do. The text outside the markers stays.
- `CONTRIBUTING.md`, the web and phone UI texts and `tests/ui` have no workflow-specific text and stay unchanged.
