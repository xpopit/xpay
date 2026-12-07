# Coding Workflow

*Canonical narrative of the autonomous coding workflow used in this repository:
the step workflow with exit criteria, the behavioral modes, failure recovery,
when to ask the owner, and the evidence rule. Written 2026-12-07 in English.*

This document is the long form. The short form lives in
[.agents/skills/coding-workflow/SKILL.md](../.agents/skills/coding-workflow/SKILL.md);
the entry point every agent reads first is [AGENTS.md](../AGENTS.md), which
holds the mode table, the hard constraints, and pointers to this file. QA gates
G01–G21 are defined in [docs/QA-PLAN.md](QA-PLAN.md); the payment security
invariants this workflow must not break are in
[docs/PAYMENT-INVARIANTS.md](PAYMENT-INVARIANTS.md).

## Behavioral modes

Nine modes. A mode is a set of behavioral instructions for the task at hand —
what to do, what not to do, and whether the owner must be asked before
proceeding.

| Mode | Use when | Owner input |
| --- | --- | --- |
| ASK | An unresolved owner decision materially affects the implementation, or two instructions conflict in a way that changes what gets built. | Required — stop and ask before proceeding. |
| EXPLORE | Read-only familiarization: locating code, reading contracts, mapping behavior. No edits. | None. |
| PLAN | Before any edit: ordered steps, files to touch, verification commands, exit criteria. | None, unless scope expands. |
| DEBUG | A failure must be reproduced and root-caused before any fix. | None. |
| CODE | Implement the approved plan with the minimal diff. | None. |
| REVIEW | Re-check the diff against the plan, conventions, payment invariants, and hard constraints. | None. |
| QA | Execute the gates that exist (G01–G21); record command, exit code, output; assign verdicts. | None. |
| REFACTOR | Structure-only change with identical behavior, verified by rerunning the same tests. | None. |
| AUTO | Proceed plan → implement → verify without intermediate prompts, staying inside the hard constraints. | Escalates automatically on rule conflicts, unresolved decisions, or exhausted retry budget. |

### How modes are selected — without a separate runtime

Modes are instructions, not processes. Nothing in this repository starts,
switches, or enforces a mode at runtime; there is no mode daemon and no
separate coding-agent runtime (the hard constraints in
[AGENTS.md](../AGENTS.md) forbid adding one — no GoClaw, no Pi, no ZCode
backend integration, no new agent runtime). Selection happens entirely
through documents the already-running agent reads:

1. **The task ask names a mode** when one applies ("review this", "debug
   failure X"). An explicit mode wins.
2. **Default by task type**, using the table above: a question → ASK or
   EXPLORE; a bug or red check → DEBUG; a change with a known shape → PLAN,
   then CODE; a finished diff → REVIEW, then QA; a well-understood routine
   change inside the hard constraints → AUTO.
3. **Skills select by description.** Each skill under `.agents/skills/`
   states when to use it in its frontmatter; loading the skill loads the
   mode's behavior with it.
4. **Modes compose into the step workflow below.** EXPLORE and DEBUG cover
   the early steps, PLAN covers planning, CODE covers implementation, QA
   covers VERIFY, REVIEW covers REVIEW — the mode tells the agent which
   posture to hold while it walks the steps.
5. **The agent declares its current mode** in its reply when the mode is not
   obvious from the task, so the owner can correct it.

AUTO never overrides the hard constraints, the payment invariants, the
evidence rule, or the owner-decision rule; when it hits one of those, it
escalates instead of proceeding.

## The workflow

Work the steps in order: UNDERSTAND → EXPLORE → REPRODUCE → INVESTIGATE →
ROOT CAUSE → PLAN → IMPLEMENT → VERIFY → REVIEW → COMPLETE → LEARN. For a
simple, well-understood change some steps are one line; for a bug they are the
bulk of the task. Never skip ROOT CAUSE and VERIFY. Do not stop after
producing a plan unless owner approval is required — continue until the
acceptance criteria are satisfied or a genuine blocker requires escalation.

**1. UNDERSTAND** — Restate the task, the constraints that apply (hard
constraints from [AGENTS.md](../AGENTS.md), owner decisions, payment
invariants), and what "done" means. Resolve terminology against
[docs/PAYMENT-INVARIANTS.md](PAYMENT-INVARIANTS.md) and the planning docs
before interpreting the task your own way.
*Exit criteria:* the task, its constraints, and its done criteria are written
down before any edit.

**2. EXPLORE** — Read-only: locate the relevant code, contracts, tests, and
docs. Cite `path:line` for everything you rely on. Do not modify files in
this step.
*Exit criteria:* affected files and behaviors are identified with citations;
no files modified yet.

**3. REPRODUCE** — For any bug or failing check: rerun the failing command
yourself and capture the raw output plus exit code. If it cannot be
reproduced, say so plainly — never describe a failure you have not observed
as if you had.
*Exit criteria:* a reproduction command and its raw output are recorded, or
an honest "not reproducible" note with what was attempted.

**4. INVESTIGATE** — Gather evidence around the reproduction: logs, call
paths, state, recent changes, related tests. Record raw error output, not
paraphrases. Trace dependencies and affected business flows (including
settlement and reconciliation paths when money is involved).
*Exit criteria:* an evidence set sufficient to explain the failure exists;
each item cited to a file, log, or command output.

**5. ROOT CAUSE** — Identify the underlying cause before proposing any fix.
A symptom-level patch without a cause is not a fix. Prefer the explanation
that accounts for all observed evidence, not just the last error line.
*Exit criteria:* the cause is stated with `file:line` (or equivalent
evidence) and is consistent with the reproduction and the evidence set.

**6. PLAN** — Ordered steps: files to touch, changes to make, the commands
that will verify each step, and risks. Check the plan against the hard
constraints and [docs/PAYMENT-INVARIANTS.md](PAYMENT-INVARIANTS.md); check
open questions against the owner-decision rule below.
*Exit criteria:* the plan is minimal, ordered, and has a verification
command per step; any plan that would violate a constraint is stopped here,
not in IMPLEMENT.

**7. IMPLEMENT** — Make the smallest change that fulfills the plan. Stay
inside the planned files; if the plan must change, update the plan first.
Do not modify unrelated components and do not change business rules without
approval.
*Exit criteria:* the diff is complete and consistent with the plan.

**8. VERIFY** — Run the checks that exist for the change (gates G01–G21 in
[docs/QA-PLAN.md](QA-PLAN.md)). Record command, exit code, and output for
each. This step obeys the evidence rule below without exception.
*Exit criteria:* every claimed check has executed evidence; unexecuted checks
are reported as not run.

**9. REVIEW** — Re-read the diff against the plan, coding conventions,
payment invariants, and hard constraints. Check links and citations you
added. Look for scope creep: anything in the diff the plan did not call for.
*Exit criteria:* issues found are fixed, or explicitly listed as follow-ups.

**10. COMPLETE** — Report what changed, what was verified with evidence, what
was not run, and what remains blocked. The status report must match the
evidence behind it.
*Exit criteria:* the report contains no unexecuted test marked PASS and no
claim without a citation to evidence.

**11. LEARN** — If something non-obvious happened (broken toolchain, odd
failure, a claim you had to correct), record it as a failure pattern or a
verified case under `.knowledge/` following
[.knowledge/failure-patterns/README.md](../.knowledge/failure-patterns/README.md).
Promote only verified solutions — never a fix that was not confirmed by a
rerun.
*Exit criteria:* the lesson is recorded, or an explicit "nothing worth
recording".

## Failure recovery

```
FAIL → STOP → ROOT CAUSE → FIX → RERUN
```

1. On FAIL: **stop** the current action. Do not continue downstream steps on
   a failed result, and do not retry the same strategy unchanged.
2. Record the raw output and exit code before anything else (see
   [.knowledge/failure-patterns/README.md](../.knowledge/failure-patterns/README.md)).
3. Go back to INVESTIGATE and ROOT CAUSE for the new failure — the fix is
   derived from the cause, not from the hope that a rerun will pass.
4. Fix, then rerun **the same check that failed**. A different, passing check
   does not clear the original failure.
5. **Detect repeated failed strategies.** The same check failing three times,
   or two different strategies failing on the same check, counts as a
   repeated failed strategy. Stop iterating variants and reassess the root
   cause — or escalate.
6. **Escalate when the retry budget is exhausted.** The budget is three
   attempts per check; any attempt that would require violating a hard
   constraint is escalated immediately instead of attempted. Escalation means:
   stop, and report the failure history, the raw logs, what was tried, what
   failed, and what is needed from the owner.

Never report a failed task as completed. Planning is not completion, code
generation is not completion, and a build that passed is not a test that
passed.

## When to ask the owner

**Ask only when an unresolved decision materially affects implementation.**
Do not ask for anything the repository already answers.

Ask when:

- The change depends on an open decision in the decision register
  (`xpay-platform/docs/DECISIONS-REQUIRED.md`, indexed by
  `.planning/DECISIONS-REQUIRED.md`) — for example provider sandbox
  semantics (D01), asset/precision policy (D02), or k6 thresholds (D08).
- Two instructions conflict (AGENTS.md, skills, planning docs) and the
  conflict changes what you would build or delete.
- The work would touch production payment systems, secrets, or data marked
  read-only — the hard constraints require explicit authorization first.
- Evidence needed to proceed does not exist and cannot be gathered locally
  (for example, a provider callback you are told to verify but cannot reach).
- A failure keeps recurring after the retry budget above is exhausted.

Do not ask when:

- An existing doc, decision, or test already answers the question — cite it.
- The step is ordinary exploration, planning, or verification.
- You can proceed safely within the hard constraints and record the
  assumption.

If a rule is unresolved and blocks the work, stop the affected work and
report the blockage instead of guessing. Asking is never the wrong move when
the decision is genuinely the owner's — the rule cuts both ways: do not burn
owner attention on questions the repository has already answered.

## Evidence rule

**Never mark an unexecuted test as PASS.** A check counts as passed only if
you ran it in this task and can quote the command, its exit code, and its
output. Everything else is "not run" — say so.

- Every verdict comes from the four allowed values in
  [docs/QA-PLAN.md](QA-PLAN.md): PASS, FAIL, BLOCKED, NOT_APPLICABLE — and
  every non-PASS verdict carries a written reason.
- Agent self-report is not verification; neither is a plan, a diff, or a
  green build standing in for the test that was asked for.
- Fabricating, extrapolating, or "remembering" a result is forbidden. A test
  that could not run (missing dependency, broken environment) is BLOCKED with
  the reason, not PASS.
- Raw evidence (command output, logs) is preserved; summaries may accompany
  it but never replace it.

## Related documents

- [AGENTS.md](../AGENTS.md) — role summary, mode table, hard constraints,
  workflow pointers.
- [.agents/skills/coding-workflow/SKILL.md](../.agents/skills/coding-workflow/SKILL.md)
  — short form of this workflow, including the when-to-ask and failure-recovery
  quick reference.
- [docs/QA-PLAN.md](QA-PLAN.md) — gates G01–G21: purpose, command, required
  evidence, verdicts, phase mapping.
- [docs/PAYMENT-INVARIANTS.md](PAYMENT-INVARIANTS.md) — payment security
  invariants and the trust rule for SMS/notification/OCR evidence.
- [.agents/skills/qa-gates/SKILL.md](../.agents/skills/qa-gates/SKILL.md) and
  [.agents/skills/payment-invariants/SKILL.md](../.agents/skills/payment-invariants/SKILL.md)
  — checklists for the two references above.
- `xpay-platform/docs/DECISIONS-REQUIRED.md` (canonical decision register,
  plain path) and [.planning/DECISIONS-REQUIRED.md](../.planning/DECISIONS-REQUIRED.md)
  (repository index of the register).
- [.knowledge/failure-patterns/README.md](../.knowledge/failure-patterns/README.md)
  — where LEARN records failure patterns and where failure recovery reads
  raw-log conventions.
