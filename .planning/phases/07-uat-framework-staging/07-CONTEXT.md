# Phase 7: UAT Framework & Staging - Context

**Gathered:** 2026-12-12
**Status:** Ready for planning
**Source:** Milestone v1.1 owner decisions (recorded in `.planning/PROJECT.md` Current Milestone + `.planning/REQUIREMENTS.md` v1.1; owner delegated remaining choices 2026-12-12 — "ทำให้เสร็จ ไม่ต้องถามเยอะ"; no /gsd-discuss-phase run)

<domain>
## Phase Boundary

Phase 7 delivers the **environment and inventory layer** that phases 8–11 execute against:

1. A fixed, documented staging URL as the standard UAT environment (ENV-01)
2. A recorded run of the existing automated gates against the target, with command + exit code + evidence (ENV-02)
3. Documented local demo reproduction (hub + simulator + payment-tester) for owner-side reproduction (ENV-03)
4. A complete UAT checklist inventory covering every area of xPay — steps, expected result, evidence/status column — as the backbone for phases 8–9 (UAT-01)

Phase 7 does **not** execute the flows itself (that is phases 8–9), does not write the Thai summaries (phase 10), and does not touch UI/help links (phase 11).

</domain>

<decisions>
## Implementation Decisions

### Environment (locked)
- Staging URL is the standard UAT environment; merchant walkthroughs assume it (owner: staging + Thai standard, 2026-12-12)
- Local demo = repo `make dev`-style hub + checkout simulator + `examples/payment-tester` per `docs/quickstart.md`
- UAT runs use test/simulator modes only — never production payment systems (hard constraint in AGENTS.md)
- Existing ops evidence builds on `docs/OPERATIONS-RUNBOOK.md` (Round 2 staging/TLS/backup drills passed, DRILL_EXIT=0)

### Checklists (locked)
- Every platform area gets a checklist with: steps, expected result, evidence/status column (UAT-01)
- Inventory must cover: setup/first-run, API `/v1`, operator console, pay page, checkout simulator, outbound/inbound webhooks, refunds, apps/keys, providers/routing, settings — plus pointer rows for SDK/examples, connectors, subscriptions, disputes, invoices, payouts, OIDC/MCP (those are executed in phase 9)
- v1 = checklists run by hand + existing smoke/CI; no new full automation required (owner chose option 1, 2026-12-12)
- Every checklist row links to its usage-doc section (DOC-03 dependency — doc targets may be placeholders until phase 10)

### Evidence (locked)
- Every gate run records: exact command, exit code, output/summary (AGENTS.md: PASS only with executed evidence)
- Checklists live in-repo under `docs/` so they version with the code

### Claude's Discretion
- Exact checklist file naming/split (one file vs per-area files) and table columns beyond the required three
- Whether to extend the existing `docs/UAT-GUIDE.md` (634 lines, Thai, deposit-withdraw + QA suite) or add a new inventory file alongside it
- Which existing smoke scripts to wire into ENV-02 (candidates: `scripts/smoke.sh`, `scripts/e2e-full.sh`, `scripts/ci.sh`)
- Staging host details if Round 2 ops artifacts already define one — reuse rather than invent

</decisions>

<canonical_refs>
## Canonical References

**Downstream agents MUST read these before planning or implementing.**

### Scope & requirements
- `.planning/REQUIREMENTS.md` — v1.1 section: ENV-01..03, UAT-01 (this phase's REQ-IDs) + out-of-scope list
- `.planning/ROADMAP.md` — Track C, `### Phase 7` section: goal + success criteria
- `.planning/PROJECT.md` — Current Milestone v1.1 section: goal, target features, key context

### Existing UAT / Thai artifacts (build on these, do not duplicate)
- `docs/UAT-GUIDE.md` (+ `.html`/`.pdf`) — existing Thai UAT guide: deposit-withdraw demo + 13 QA suites
- `docs/xpay-guide-th.md` — existing Thai usage guide for the Docker set at `10.252.1.2`
- `docs/quickstart.md` — local hub + checkout quickstart (local demo reproduction source)
- `docs/OPERATIONS-RUNBOOK.md` — staging/ops runbook (Round 2 drills passed)

### Environment & tooling
- `scripts/smoke.sh`, `scripts/e2e-full.sh`, `scripts/ci.sh` — existing automated gates for ENV-02
- `examples/payment-tester/` — standalone payment test app (worktree `xPay-payment-tester`)
- `docs/QA-PLAN.md` — gates G01–G21 definitions (verdicts PASS/FAIL/BLOCKED/NOT_APPLICABLE)

### Invariants (never violate)
- `docs/PAYMENT-INVARIANTS.md` + `.agents/skills/payment-invariants/SKILL.md` — money-path rules
- `AGENTS.md` hard constraints — no production payment systems, no fabricated test results, no secrets in docs

</canonical_refs>

<specifics>
## Specific Ideas

- Reuse the Round 2 staging evidence trail (`.re/round2/closure-matrix.md`, `docs/OPERATIONS-RUNBOOK.md`) instead of rebuilding ops from scratch
- Checklist rows follow the UAT-GUIDE.md style already familiar to the Thai tester audience (ขั้น / รายการ / ผลที่ควรเห็น) plus an evidence column
- `docs/` already embeds via `docs/embed.go` — new docs must pass `docs/docs_links_test.go` / `docs/workflows_test.go` conventions
- Staging URL placeholder should be centralized (one doc line) so phases 8–11 all reference the same source

</specifics>

<deferred>
## Deferred Ideas

- Full automation of every UAT path — later milestone (v1.1 out of scope, see REQUIREMENTS.md)
- Production deployment / real-money flows — out of scope
- Phase 8–11 deliverables (flow execution, Thai summaries, UI help) — separate phases

</deferred>

---

*Phase: 7-uat-framework-staging*
*Context gathered: 2026-12-12 via milestone owner decisions (no discuss-phase)*
