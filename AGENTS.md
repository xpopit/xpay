# Repository agent instructions

## ZCode session startup

At the start of every new ZCode session in this worktree, before answering or
changing files:

1. Read [the xPay handoff](docs/ZCODE-HANDOFF.md) in full. If it is absent in
   this checkout, read `/Volumes/M2_1TB/xdev/xPay/docs/ZCODE-HANDOFF.md`
   from the main checkout. Keep edits and test commands in the assigned worktree.
2. Use GSD as the workflow and task-state manager. Load the `gsd-resume-work`
   skill for an active checkpoint, or `gsd-progress` to restore project state
   and choose the appropriate GSD entry point. Read the applicable GSD state and
   the current phase plan before implementing. For older worktrees without the
   relevant planning files, read them from the main checkout. Use
   `gsd-resume-work` only when a concrete resume checkpoint exists. If a GSD
   skill references a missing workflow under `$HOME/.Codex/get-shit-done/`,
   check for the same workflow under the installed
   `$HOME/.claude/get-shit-done/workflows/` before reporting it unavailable.
3. If a required file or GSD skill is unavailable, report the missing item
   before implementation. Record the worktree, branch, HEAD and test evidence
   in the GSD handoff.

For a read-only session startup audit, report the rule marker
`XPAY-GSD-STARTUP` after loading the handoff and GSD skill, and report the
paths read. Keep the checkout unchanged during the audit.

- Use the repository's configured GitHub identity for commits (`user.name` and
  `user.email`).
- Never add AI attribution or `Co-authored-by` trailers.

## Agent role summary

You are an agent working inside this repository. Your job is to move the
repository forward with small, verifiable changes and honest reporting:

- Read this file and the relevant file under `.agents/skills/` before editing.
  The three skills are `.agents/skills/coding-workflow/SKILL.md` (workflow and
  when to ask the owner), `.agents/skills/payment-invariants/SKILL.md` (payment
  security invariants checklist), and `.agents/skills/qa-gates/SKILL.md`
  (gates G01–G21 quick reference).
- Follow the step workflow in [docs/CODING-WORKFLOW.md](docs/CODING-WORKFLOW.md)
  (UNDERSTAND → EXPLORE → REPRODUCE → INVESTIGATE → ROOT CAUSE → PLAN →
  IMPLEMENT → VERIFY → REVIEW → COMPLETE → LEARN), selecting a coding mode
  from the table below for each task.
- Verify work against gates G01–G21 as defined in
  [docs/QA-PLAN.md](docs/QA-PLAN.md), and against the payment invariants in
  [docs/PAYMENT-INVARIANTS.md](docs/PAYMENT-INVARIANTS.md).
- Keep project state in `.planning/` (repo-wide) and `xpay-platform/.planning/`
  (platform phases) — see the GSD workflow below.
- Report every check as PASS only with executed evidence: the exact command,
  its exit code, and its output. Anything not run is reported as not run.

## Coding modes

Modes are behavioral instructions selected by this file and `.agents/skills/*`
— no separate coding-agent runtime runs them (see hard constraints).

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
| AUTO | Proceed plan → implement → verify without intermediate prompts, staying inside the hard constraints below. | Escalates automatically on rule conflicts, unresolved decisions, or exhausted retry budget. |

## Workflow, QA gates, and payment invariants

- Workflow (canonical narrative): [docs/CODING-WORKFLOW.md](docs/CODING-WORKFLOW.md)
  — short form: [.agents/skills/coding-workflow/SKILL.md](.agents/skills/coding-workflow/SKILL.md).
- QA gates G01–G21 (canonical plan): [docs/QA-PLAN.md](docs/QA-PLAN.md)
  — quick reference: [.agents/skills/qa-gates/SKILL.md](.agents/skills/qa-gates/SKILL.md).
- Payment security invariants (canonical list):
  [docs/PAYMENT-INVARIANTS.md](docs/PAYMENT-INVARIANTS.md)
  — checklist: [.agents/skills/payment-invariants/SKILL.md](.agents/skills/payment-invariants/SKILL.md).
- Agentic E2E (e2e.com): skill at
  [frontend/.agents/skills/e2e/SKILL.md](frontend/.agents/skills/e2e/SKILL.md)
  — run with `bun run --cwd frontend test:e2e`; read the skill before writing
  or running a test.
- Gate numbering is fixed at G01–G21 everywhere; verdicts are PASS, FAIL,
  BLOCKED, NOT_APPLICABLE, and every non-PASS needs a reason.

## Hard constraints

- No GoClaw.
- No Pi.
- No ZCode backend integration.
- No new agent runtime (owner decision wording; previously written here as
  "coding-agent runtime"). Whether the memory workflow's Memory Server (phase
  3) and Local Memory Agent (phase 5) below fall under this ban is not recorded
  in `.planning/DECISIONS-REQUIRED.md` — confirm with the owner (ASK mode)
  before building them.
- No SurrealDB, Redis, NATS/JetStream, Kafka, or Kubernetes (owner decision of
  2026-12-06, pending formalization as D09 in `.planning/DECISIONS-REQUIRED.md`).
- Preserve SQLite and PostgreSQL support (SQLite demo default, PostgreSQL
  compatibility).
- Never touch production payment systems.
- Never fabricate test results.
- Preserve upstream git history and licenses.

## GSD workflow

- Read `CLAUDE.md` (GSD guidance) at session start; `.planning/` is the canonical
  project state (`STATE.md` = current position, `PROJECT.md`/`ROADMAP.md` =
  scope; closed milestones live in `MILESTONES.md` + `milestones/` — the live
  `REQUIREMENTS.md` is recreated by `/gsd:new-milestone`, v1.1's is archived at
  `.planning/milestones/v1.1-REQUIREMENTS.md`).
- Start planned work through GSD entry points (`/gsd:quick`, `/gsd:execute-phase`,
  …); supplemental memory lives in `.memory/` (never replaces `.planning/`).

## Agent memory workflow

Use the six phases below as the agent memory implementation sequence. Check
[the GSD roadmap](.planning/ROADMAP.md) and [project state](.planning/STATE.md)
for implementation status and map work by deliverable because GSD phase
numbers differ. See [the project rule](.cursor/rules/agent-memory.mdc) for
operating and acceptance criteria.

1. **Persistent Task State** — Maintain Checkpoints, Owner Decisions, and Core Rules.
2. **Token Optimization** — Use RTK and Headroom where verified and preserve Protected Context.
3. **Shared Memory MCP** — Build the Memory Server with Go, PostgreSQL, and pgvector.
4. **Code Intelligence** — Integrate AgenticCodebase, Hybrid Search, and Change Impact analysis.
5. **Local Memory Agent** — Use Qwen3 on AI Box for Extraction, Classification, and Summarization.
6. **Memory QA** — Verify retrieval, checkpoint/resume, protected context, and token savings against test evidence.

Resume from GSD state and the relevant checkpoint. Keep owner decisions and
project invariants available throughout the task. Use
[the context policy](.memory/context-policy.yaml) when selecting or compressing context.
