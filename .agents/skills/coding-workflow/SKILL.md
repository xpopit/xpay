---
name: coding-workflow
description: >-
  The repository's autonomous coding workflow — UNDERSTAND, EXPLORE,
  REPRODUCE, INVESTIGATE, ROOT CAUSE, PLAN, IMPLEMENT, VERIFY, REVIEW,
  COMPLETE, LEARN — plus when to ask the owner and how to recover from
  failures. Use when starting, debugging, or reviewing any change in this
  repository.
---

# Coding workflow

This skill is the short form of the workflow. The canonical narrative lives in
[docs/CODING-WORKFLOW.md](../../../docs/CODING-WORKFLOW.md) (this skill remains
the condensed form of it). Related references:
[docs/QA-PLAN.md](../../../docs/QA-PLAN.md) (gate definitions, G01–G21),
[docs/PAYMENT-INVARIANTS.md](../../../docs/PAYMENT-INVARIANTS.md) (payment
security invariants), and `AGENTS.md` (role summary, coding modes, hard
constraints).

Work the steps in order. For a simple, well-understood change some steps are
one line; for a bug they are the bulk of the task. Never skip ROOT CAUSE and
VERIFY.

## The workflow

| # | Step | What you do | Exit criteria |
| --- | --- | --- | --- |
| 1 | UNDERSTAND | Restate the task, the constraints that apply (AGENTS.md hard constraints, owner decisions), and what "done" means. | Task, constraints, and done criteria written down before any edit. |
| 2 | EXPLORE | Read-only: locate the relevant code, contracts, tests, and docs. Cite `path:line` for what you rely on. | Affected files and behaviors identified; no files modified yet. |
| 3 | REPRODUCE | For any bug or failing check: rerun the failing command yourself and capture raw output plus exit code. If it cannot be reproduced, say so plainly. | Reproduction command and raw output recorded, or an honest "not reproducible" note. |
| 4 | INVESTIGATE | Gather evidence around the reproduction: logs, call paths, state, recent changes. Record raw error output, not paraphrases. | Evidence set sufficient to explain the failure. |
| 5 | ROOT CAUSE | Identify the underlying cause before proposing any fix. A symptom-level patch without a cause is not a fix. | Cause stated with `file:line` evidence. |
| 6 | PLAN | Ordered steps: files to touch, changes to make, commands that will verify each step, and risks. Check the plan against AGENTS.md hard constraints and payment invariants. | Plan is minimal, ordered, and has a verification command per step. |
| 7 | IMPLEMENT | Make the smallest change that fulfills the plan. Stay inside the planned files; if the plan must change, update it first. | Diff complete and consistent with the plan. |
| 8 | VERIFY | Run the checks that exist for the change (see [docs/QA-PLAN.md](../../../docs/QA-PLAN.md) for gates G01–G21). Record command, exit code, and output for each. | Every claimed check has executed evidence; unexecuted checks are reported as not run. |
| 9 | REVIEW | Re-read the diff against the plan, coding conventions, payment invariants, and hard constraints. Check links and citations you added. | Issues fixed or explicitly listed as follow-ups. |
| 10 | COMPLETE | Report what changed, what was verified with evidence, what was not run, and what remains blocked. | Status report matches the evidence; no unexecuted test marked PASS. |
| 11 | LEARN | If something non-obvious happened (broken toolchain, odd failure, corrected claim), record it as a failure pattern or verified case under `.knowledge/` following the format of `.knowledge/failure-patterns/README.md`. | Lesson recorded, or an explicit "nothing worth recording". |

## When to ask the owner

Ask the owner only when an unresolved decision materially affects
implementation. Do not ask for anything the repository already answers.

Ask when:

- The change depends on an open decision in the decision register
  (`xpay-platform/docs/DECISIONS-REQUIRED.md`, indexed by
  `.planning/DECISIONS-REQUIRED.md`) — for example provider sandbox semantics
  (D01), asset/precision policy (D02), or k6 thresholds (D08).
- Two instructions conflict (AGENTS.md, skills, planning docs) and the conflict
  changes what you would build or delete.
- The work would touch production payment systems, secrets, or data marked
  read-only — hard constraints require explicit authorization first.
- Evidence needed to proceed does not exist and cannot be gathered locally
  (for example, a provider callback you are told to verify but cannot reach).
- A failure keeps recurring after the retry budget below is exhausted.

Do not ask when:

- An existing doc, decision, or test already answers the question — cite it.
- The step is ordinary exploration, planning, or verification.
- You can proceed safely within the hard constraints and record the assumption.

If a rule is unresolved and blocks the work, stop the affected work and report
the blockage instead of guessing.

## Failure recovery

`FAIL → STOP → ROOT CAUSE → FIX → RERUN`

1. On FAIL: stop. Do not retry the same strategy unchanged.
2. Record the raw output and exit code (see `.knowledge/failure-patterns/README.md`
   FP-003).
3. Go back to INVESTIGATE and ROOT CAUSE for the new failure.
4. Fix, then rerun the same check that failed.
5. Detect repeats: if the same check fails three times, or two different
   strategies fail on the same check, treat it as a repeated failed strategy.
6. Escalate when the retry budget is exhausted (three attempts, or any attempt
   that would require violating a hard constraint): stop, and report the
   failure history, what was tried, and what you need from the owner.

## Evidence rule

Never mark an unexecuted test as PASS. A check counts as passed only if you ran
it in this task and can quote the command and its output. Everything else is
"not run" — say so.
