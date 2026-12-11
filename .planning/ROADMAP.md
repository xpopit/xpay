# Repository Roadmap (repo-wide index)

> **Source of truth — platform phase table (00–13):** [`xpay-platform/.planning/ROADMAP.md`](../xpay-platform/.planning/ROADMAP.md).
> This file does **not** duplicate that table. Phase rows, requirements, completion evidence and plan checklists are edited **only** at the platform path (anti dual-source-drift rule).
> **Source of truth — current phase position:** [`xpay-platform/.planning/STATE.md`](../xpay-platform/.planning/STATE.md).
> **Source of truth — decisions:** [`xpay-platform/.planning/DECISIONS-REQUIRED.md`](DECISIONS-REQUIRED.md) (repo-level index) → [`../xpay-platform/.planning/DECISIONS-REQUIRED.md`](../xpay-platform/.planning/DECISIONS-REQUIRED.md).

*Last updated: 2026-12-12 — Track C (milestone v1.1 Platform Demo & UAT) added; platform track unchanged.*

## Track A — Legacy xPay (maintenance)

- **Scope:** keep the Go monolith payment hub healthy — bug fixes, security patches, dependency and CI upkeep. Entry points: repo-root `go.mod`, `cmd/`, `internal/`, `connectors/`, `frontend/`.
- **This cycle:** untouched — no legacy work is planned or executed in this cycle (see [STATE.md](STATE.md)).
- No phase table for this track: legacy work is ad hoc maintenance, not phased deliverables.

## Track B — xpay-platform (phases 00–13)

The canonical phase table — phase → goal → requirements → completion evidence, plus the Phase 00, 01 and 02 plan checklists — lives at:

**[`xpay-platform/.planning/ROADMAP.md`](../xpay-platform/.planning/ROADMAP.md)**

Position summary only (not a copy of the table): the platform runs 14 phases, **00 Repository Audit → 13 Deployment**. Current position — Phase 00 done, Phase 01 (Architecture) **closed**, Phase 02 (Infrastructure) **built and current** — is held in [`xpay-platform/.planning/STATE.md`](../xpay-platform/.planning/STATE.md).

### This cycle's roadmap position — final

1. Workflow docs (repo-level planning set — `.planning/STATE.md`, `.planning/ROADMAP.md`, `.planning/DECISIONS-REQUIRED.md` — plus `AGENTS.md`, `docs/CODING-WORKFLOW.md`, `docs/QA-PLAN.md`, `docs/PAYMENT-INVARIANTS.md`, `.agents/skills/*/SKILL.md`, `.knowledge/*/README.md`) — **done**
2. Phase 01 close — **done** (plan 01-01 checked at the platform path)
3. Phase 02 build (Infrastructure) — **done** (plan 02-01 checked at the platform path; cargo gates + stack health passed, full gate table in the platform STATE)
4. Next: Phase 03 Identity

## Track C — Milestone v1.1: Platform Demo & UAT (phases 7–11)

Repo-root GSD milestone (continues numbering after memory milestone phases 1–6).
Scope and REQ definitions: [`REQUIREMENTS.md`](REQUIREMENTS.md) section "Milestone v1.1".
This table is the phase source of truth **for this track only** (platform 00–13 stays at its path).

| # | Phase | Goal | Requirements | Success criteria |
|---|-------|------|--------------|------------------|
| 7 | UAT Framework & Staging | Fix the UAT environment and inventory checklists for every module | ENV-01..03, UAT-01 | 1. Staging URL documented and reachable 2. Gate run recorded with command+exit+evidence 3. Checklist inventory covers every platform area with steps+expected+evidence columns |
| 8 | Core Money Path UAT | Prove the money path end-to-end on staging | UAT-02..06 | 1. Create→checkout→simulator→API-confirm passes 2. Refund reflected with ledger evidence 3. Dashboard walkthrough passes 4. Signed webhook delivery verified 5. Merchant completes demo from Thai guide alone |
| 9 | Extended Modules UAT | Cover SDK/examples, connectors, billing modules, admin | UAT-07..10 | 1. SDK/examples checklists pass 2. Every connector has a passing or explicitly-reasoned skipped row 3. Subscriptions/disputes/invoices/payouts pass 4. OIDC/MCP/audit rows pass or marked not-configured with reason |
| 10 | Thai Usage Docs | Thai usage summaries for each area, indexed and linked from checklists | DOC-01..03 | 1. Thai summary per area exists 2. `/docs` index links all of them 3. Every checklist links its doc section |
| 11 | UI Help | Thai overview on home + contextual help in dashboard | HELP-01..03 | 1. Home shows Thai overview with doc links 2. Dashboard pages show contextual help links 3. Link check passes with zero broken links |

**Coverage:** all 19 v1.1 requirements (ENV/UAT/DOC/HELP) mapped exactly once (see REQUIREMENTS.md Traceability).

**Ordering rationale:** environment + inventory (7) before executing flows (8–9); docs (10) before UI help (11) so help links have targets.

## Anti-drift rule

This file and the platform files must never both carry a phase table. For any phase's requirements, plans, or evidence, open the cited platform path. If this index and a platform file disagree, the platform file wins and this index is wrong — fix this index, not the platform file. Track C's table is repo-root GSD milestone state (memory + UAT tracks) and is not the platform table — platform phase rows are never edited here.
