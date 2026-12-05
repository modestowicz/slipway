# Reviewer agent fix

In agents and workflow definitions: when the reviewer agent returns its result, it should be passed by orchestrator to the resumed developer agent, to confirm or reject and fix if confirmed. The developer agent should then return the result data table similar to the reviewer agent output, but saying additionaly what was fixed, what rejected and on what grounds. The orchestrator should then update the backlog phase with that result.

## Decisions

- The developer handles every review finding: the orchestrator no longer fixes findings itself. After the review, the orchestrator resumes the same developer (from step 3) with the reviewer's table as it came. With `No findings.`, it skips the developer.
- The developer verifies each finding against the code, fixes the confirmed ones, rejects the others, and runs the phase's tests again. It replies with its usual `STATUS / CHANGED / TESTS / NOTES` lines, then a `Where | What | Verdict | Why` table: one row per finding, `Verdict` is `fixed` or `rejected`, `Why` says what was changed or the grounds for the rejection.
- The developer alone confirms or rejects each finding. The orchestrator does not check its verdicts or fixes.
- One review per phase: no re-review after the developer's fixes. The `git add -N .` and re-review step is removed.
- The phase file's `## Review` table becomes the developer's table (`Where | What | Verdict | Why`), replacing `Reported | Fixed`. The orchestrator copies it in unchanged.
- The reviewer, copywriter, designer and security agents and the security phase do not change.
- Features whose worktree already has the old `slipway-developer.md` keep it (`add_agents` never replaces a file). With the new instructions applied there through Preferences, the orchestrator's resume message to the developer states the table format, so the old agent still answers in it.
