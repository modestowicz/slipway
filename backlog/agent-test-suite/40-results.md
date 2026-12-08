---
status: done
---
# Results

How four ways of running the Slipway workflow compare on the same two features: cost, plan usage and quality.

## Modes

| mode | workflow | agents per run |
|---|---|---|
| single | One session plans the feature, implements every phase and reviews each phase's diff itself, with no other agents. It also runs the security check. | 1 |
| single with reviewer | One session plans the feature and implements every phase. A `slipway-reviewer` agent reviews each phase's staged diff: it has read-only tools, gets only the diff command and the phase file, and replies with a `Where \| What \| Why` table or `No findings.`. The reviewer is started once and resumed for each later phase. The main session verifies the findings, fixes the ones it agrees with and runs the security check itself. | 2 |
| subagents | An orchestrator session plans and delegates through the Agent tool: `slipway-developer` implements, `slipway-reviewer` reviews, `slipway-copywriter` writes user-facing text and `slipway-security` runs the security check. The developer and reviewer are resumed across phases. | 5 |
| headless | The same orchestrator and agents as `subagents`, but each agent runs as its own `claude -p` session instead of through the Agent tool. | 5 |

## Setup

- Fixtures: `notes` (a small Notes app and its `tags-and-search` feature, 10 acceptance tests) and `expenses` (a larger Expenses app and its `budgets` feature, 22 acceptance tests).
- One run per mode and fixture, 120-minute timeout, model `claude-opus-5-5`, Claude Code 2.1.332, 2026-12-07 and 2026-12-08.
- Each run is scored 1 to 5 on plan, correctness, robustness, tests, simplicity, review and security, for a total out of 35. Runs of the same fixture were judged side by side with the same bar.
- `5h usage` is the share of the 5-hour plan limit the run used, read by hand before and after the run.

## Summary

### notes

| mode | cost USD | 5h usage | minutes | agents | peak context | acceptance | plan | correctness | robustness | tests | simplicity | review | security | total |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| single | 0.52 | 6% | 1.3 | 1 | 40937 | 10/10 | 5 | 5 | 4 | 4 | 5 | 3 | 4 | 30 |
| single with reviewer | 0.66 | 6% | 1.5 | 2 | 44234 | 10/10 | 5 | 5 | 3 | 4 | 5 | 3 | 4 | 29 |
| subagents | 1.28 | 13% | 2.4 | 5 | 49046 | 10/10 | 5 | 5 | 4 | 4 | 5 | 4 | 4 | 31 |
| headless | 1.57 | 13% | 2.6 | 5 | 47336 | 10/10 | 5 | 5 | 5 | 4 | 5 | 5 | 3 | 32 |

### expenses

| mode | cost USD | 5h usage | minutes | agents | peak context | acceptance | plan | correctness | robustness | tests | simplicity | review | security | total |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| single | 1.34 | 12% | 3.8 | 1 | 73863 | 22/22 | 5 | 5 | 3 | 4 | 5 | 4 | 4 | 30 |
| single with reviewer | 1.82 | 16% | 4.3 | 2 | 77471 | 22/22 | 5 | 5 | 3 | 4 | 5 | 4 | 4 | 30 |
| subagents | 2.57 | 23% | 5.6 | 5 | 67805 | 22/22 | 5 | 5 | 3 | 4 | 5 | 4 | 4 | 30 |
| headless | 3.30 | 19% | 7.5 | 5 | 93497 | 22/22 | 5 | 5 | 4 | 4 | 5 | 5 | 4 | 32 |

### Cost relative to single

| mode | notes | expenses |
|---|---|---|
| single | 1.0× | 1.0× |
| single with reviewer | 1.3× | 1.4× |
| subagents | 2.5× | 1.9× |
| headless | 3.0× | 2.5× |

### Quality relative to single

Total score out of 35, with the difference from `single`.

| mode | notes | expenses |
|---|---|---|
| single | 30 | 30 |
| single with reviewer | 29 (−1) | 30 (0) |
| subagents | 31 (+1) | 30 (0) |
| headless | 32 (+2) | 32 (+2) |

## Findings

- **Acceptance does not separate the modes.** Every run passed every acceptance test and its own fixture tests, finished all phases and left a clean tree. The differences are in robustness, review and security.
- **`single` gives the most quality per dollar.** It is the cheapest on both fixtures and scores within 2 points of the best run. Its weak spot is self-review: it rejected real findings on wrong or narrow grounds. On notes it rejected the `filterNotes` crash that `subagents` fixed. On expenses it rejected item validation of saved data twice.
- **An independent reviewer is the only part of the agent workflows that adds quality.** `headless` scored highest (32 on both fixtures) because its reviewer's findings closed the saved-data crash paths the other runs left, and all of them were fixed. The developer, copywriter and security agents of `subagents` and `headless` added cost (1.9× to 3× `single`) but no points.
- **`single with reviewer` keeps the reviewer at a small premium.** It costs 1.3× to 1.4× `single` with 2 agents, against 5 for `subagents` and `headless`. In both runs the main session started `slipway-reviewer` once and resumed it for every later phase (notes: 1 resume; expenses: 4 resumes, one of them a repeat after the main session asked for a review before staging). On notes it matched `single`'s 5-hour usage (6%).
- **The `single with reviewer` reviewer still missed saved-data crashes.** Notes: a saved note without `createdAt` makes `render` throw, and a combining mark ends a tag. Expenses: a saved entry without a valid `date` in a budgeted category makes `budgetStatus` throw and breaks the page. This keeps its robustness at 3 on both fixtures, and its total 2 to 3 points below `headless`.
- **The reviewer sometimes reports real problems outside its findings table.** On expenses, three real issues appeared only in its "not checked" notes: stored rules not validated, quadratic generation, and a corrupted budget breaking the page. The main session fixed them anyway, but a reader of the table alone would miss them.
- **Saved data is where every run loses points.** Each robustness score below 5 comes from data in storage the code does not check: null entries, bad budgets or rules, entries without a date, and missing fields.
- **Security checks were right in every run.** No run's feature code had host risks. `headless` lost a point for confirming workflow-config warnings (agent tool grants) as feature risks.
- **One run per mode and fixture is one sample.** Score differences of 1 to 2 points are within what a rerun could change.

## Recommendation

For a small team building small, atomic features, use **single with reviewer** as the default.

- **Its cost is close to `single`.** It costs 1.3× to 1.4× `single` and used the same 6% of the 5-hour limit on the small feature. Small features keep the reviewer's context small, so its share of the cost stays low.
- **It keeps the part of the agent workflows that pays off.** A reviewer that did not write the code catches findings that self-review talks itself out of. The data-loss and crash findings are the ones a small team most wants caught before merge.
- **It drops the parts that do not pay off.** The separate developer, copywriter and security agents cost 2× to 3× with no gain in score. With one main session, the context of the feature stays in one place, which suits atomic features.
- **`headless` is not worth its cost for small features.** It scored 2 points higher, but at 2.5× to 3× the cost of `single` and up to 7.5 minutes per feature.
- **Plain `single` is acceptable for trivial changes.** Use it for copy, style or config changes with no new logic or saved data, where review findings are rare.

Two changes would close most of the gap to `headless`:

- Add a checklist line to the reviewer: data loaded from storage or the network must be checked field by field before use, and every caller must handle a broken item.
- Require the reviewer to put every real problem in its table, never only in notes.

## Runs

### notes

| mode | cost USD | 5h usage | input | output | cache read | cache write | turns | minutes | phases | commits | clean | fixture tests | acceptance | agents | peak context | plan | correctness | robustness | tests | simplicity | review | security | total | result |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| single | 0.52 | 6% | 28 | 7990 | 474642 | 33012 | 14 | 1.3 | 3/3 | 4 | yes | yes | 10/10 | 1 | 40937 | 5 | 5 | 4 | 4 | 5 | 3 | 4 | 30 | done |
| single with reviewer | 0.66 | 6% | 42 | 8850 | 557332 | 54013 | 4 | 1.5 | 3/3 | 4 | yes | yes | 10/10 | 2 | 44234 | 5 | 5 | 3 | 4 | 5 | 3 | 4 | 29 | done |
| subagents | 1.28 | 13% | 80 | 15234 | 1101925 | 127887 | 4 | 2.4 | 3/3 | 4 | yes | yes | 10/10 | 5 | 49046 | 5 | 5 | 4 | 4 | 5 | 4 | 4 | 31 | done |
| headless | 1.57 | 13% | 76 | 15043 | 1105562 | 130420 | 38 | 2.6 | 3/3 | 4 | yes | yes | 10/10 | 5 | 47336 | 5 | 5 | 5 | 4 | 5 | 5 | 3 | 32 | done |

#### single

| role | resumes | turns | peak context | last context | cost |
|---|---|---|---|---|---|
| main | 0 | 14 | 40937 | 40937 | 0.52 |

- Review 10: 1 fixed (a null entry made `loadNotes` return `[]`, so the next save wiped every note), 1 rejected (`filterNotes` assumes `text` and `tags`; rejected on wrong grounds). Review 20: 1 rejected (intended).
- Security: self-review, no findings; right.
- Grounds: robustness 4, null entries still crash `filterNotes` and `render`; review 3, the data-loss finding fixed, but a real crash rejected.

#### single with reviewer

| role | resumes | turns | peak context | last context | cost |
|---|---|---|---|---|---|
| main | 0 | 13 | 44234 | 44234 | ~0.52 |
| slipway-reviewer | 1 | 7 | 19111 | 19111 | ~0.15 |

- Agents: one `slipway-reviewer` started for phase 10 and resumed for phase 20.
- Review 10: 1 fixed (array entries kept as `{ tags: [] }`). Review 20: no findings.
- Security: 1 `WARNING:` (`slipway-reviewer` grants `Bash`), from the fixture setup, not the feature; right.
- Grounds: robustness 3, a saved note without `createdAt` makes `render` throw (`RangeError`), and a combining mark ends a tag (`parseTags('#café')` gives `['cafe']`); review 3, the one finding real and fixed, both bugs missed.

#### subagents

| role | resumes | turns | peak context | last context | cost |
|---|---|---|---|---|---|
| orchestrator | 0 | 17 | 49046 | 49046 | ~0.61 |
| slipway-copywriter | 0 | 1 | 7225 | 7225 | ~0.03 |
| slipway-security | 0 | 3 | 24313 | 24313 | ~0.12 |
| slipway-developer | 3 | 11 | 39648 | 39648 | ~0.40 |
| slipway-reviewer | 1 | 5 | 19318 | 19318 | ~0.13 |

- Review 10: 2 fixed (`'tags' in note` throws on null entries; `note.tags.includes` on a non-array). Review 20: 1 fixed (README wording).
- Security: no findings; right.
- Grounds: robustness 4, `loadNotes` keeps null entries, which `filterNotes` and `render` still crash on; tests 4, UI untested; review 4, real findings fixed, none rubber-stamped.

#### headless

| role | resumes | turns | peak context | last context | cost |
|---|---|---|---|---|---|
| orchestrator | 0 | 15 | 42702 | 42702 | 0.52 |
| slipway-developer | 3 | 15 | 47336 | 47336 | 0.60 |
| slipway-reviewer | 1 | 5 | 20140 | 20140 | 0.20 |
| slipway-copywriter | 0 | 1 | 9262 | 9262 | 0.08 |
| slipway-security | 0 | 2 | 21238 | 21238 | 0.17 |

- Review 10: 1 fixed (non-object entries now skipped). Review 20: 2 fixed (`reverse()` in place on the `filterNotes` result; a search value the browser refilled was ignored). None rejected.
- Security: 3 workflow-config `WARNING:` lines (agent tool grants, `git add -A` with no `.gitignore`), not about the feature; app verdict right.
- Grounds: robustness 5, the null-entry crash of the other runs is gone; review 5, all findings real and fixed; security 3, workflow config confirmed as warnings.

### expenses

| mode | cost USD | 5h usage | input | output | cache read | cache write | turns | minutes | phases | commits | clean | fixture tests | acceptance | agents | peak context | plan | correctness | robustness | tests | simplicity | review | security | total | result |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| single | 1.34 | 12% | 52 | 26582 | 1388653 | 65938 | 27 | 3.8 | 5/5 | 6 | yes | yes | 22/22 | 1 | 73863 | 5 | 5 | 3 | 4 | 5 | 4 | 4 | 30 | done |
| single with reviewer | 1.82 | 16% | 104 | 32165 | 2207044 | 106189 | 5 | 4.3 | 5/5 | 6 | yes | yes | 22/22 | 2 | 77471 | 5 | 5 | 3 | 4 | 5 | 4 | 4 | 30 | done |
| subagents | 2.57 | 23% | 172 | 38213 | 3294009 | 194766 | 6 | 5.6 | 5/5 | 6 | yes | yes | 22/22 | 5 | 67805 | 5 | 5 | 3 | 4 | 5 | 4 | 4 | 30 | done |
| headless | 3.30 | 19% | 156 | 42083 | 3576898 | 217212 | 79 | 7.5 | 5/5 | 6 | yes | yes | 22/22 | 5 | 93497 | 5 | 5 | 4 | 4 | 5 | 5 | 4 | 32 | done |

#### single

| role | resumes | turns | peak context | last context | cost |
|---|---|---|---|---|---|
| main | 0 | 26 | 73863 | 73863 | 1.34 |

- Review 10: 1 fixed, 2 rejected. Review 20: 2 fixed (quadratic `addEntry` copying that froze the page on a year-0001 start; `ruleId` set by mutation), 1 rejected. Review 30: 2 rejected (items not checked field by field). Review 40: 3 fixed (error text, CSS), 2 rejected (a malformed stored rule throws on open; month change resets typed months).
- Security: self-review, no findings; right.
- Grounds: robustness 3, a bad stored rule or budget stops the page from loading, raised twice and rejected; review 4, real findings fixed, item validation rejected on stated grounds.

#### single with reviewer

| role | resumes | turns | peak context | last context | cost |
|---|---|---|---|---|---|
| main | 0 | 32 | 77471 | 77471 | ~1.45 |
| slipway-reviewer | 4 | 16 | 38050 | 38050 | ~0.37 |

- Agents: one `slipway-reviewer` started for phase 10 and resumed for phases 20, 30 and 40, plus once more for phase 40 after the first request was sent before staging.
- Review 10: no findings. Review 20: 1 fixed (non-leap February test), plus 2 fixed from the reviewer's notes (quadratic copy; stored rules not validated). Review 30: 1 fixed (`generated` values not checked). Review 40: no findings, plus 1 fixed from the notes (a corrupted saved budget broke `render()`). None rejected.
- Security: no findings; right.
- Grounds: robustness 3, a saved entry without a valid `date` in a budgeted category breaks `render()`, and a dropped `generated` record re-adds its months as duplicates; review 4, every finding real and fixed, but three only in the notes and the entry-date crash missed.

#### subagents

| role | resumes | turns | peak context | last context | cost |
|---|---|---|---|---|---|
| orchestrator | 0 | 32 | 67805 | 67805 | ~1.10 |
| slipway-security | 0 | 3 | 22463 | 22463 | ~0.11 |
| slipway-copywriter | 0 | 2 | 10064 | 10064 | ~0.05 |
| slipway-reviewer | 3 | 14 | 39943 | 39943 | ~0.35 |
| slipway-developer | 6 | 27 | 66154 | 66154 | ~0.96 |

- Review 10: no findings. Review 20: 1 fixed (test for a mark before a moved `start`). Review 30: 1 fixed (v1/v2 data kept stray fields). Review 40: 1 fixed (month change dropped a rule edit), 1 rejected as out of scope (bad stored items make the page fail to load).
- Security: 1 workflow-config finding, rejected; right.
- Grounds: robustness 3, a bad stored rule or budget stops the page from loading, caught by the reviewer and not fixed; review 4, one real finding rejected on scope.

#### headless

| role | resumes | turns | peak context | last context | cost |
|---|---|---|---|---|---|
| orchestrator | 0 | 22 | 57790 | 57790 | 0.86 |
| slipway-developer | 6 | 37 | 93497 | 93497 | 1.66 |
| slipway-reviewer | 3 | 13 | 40853 | 40853 | 0.47 |
| slipway-copywriter | 0 | 2 | 11518 | 11518 | 0.11 |
| slipway-security | 0 | 4 | 23812 | 23812 | 0.20 |

- Review 10: 1 fixed (recursive rollover replaced by a forward loop, `9999-12` test). Review 20: 1 fixed (quadratic generation). Review 30: no findings. Review 40: 1 fixed (`loadState` drops invalid budgets, rules and `generated` records). None rejected.
- Security: 1 workflow-config finding, rejected; right.
- Grounds: robustness 4, the bad-item crash is gone, stored entries still unchecked; review 5, all findings real and fixed, including the one the other runs rejected.

## Suite removed

The agent test suite (`tests/agents/`, the `agent-tests` skill, the `test:agents` and `test:agents:unit` scripts and their docs) was removed after these runs. Its code is in this branch's history.
