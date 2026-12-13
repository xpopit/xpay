# Repository Roadmap (repo-wide index)

> **Source of truth — platform phase table (00–13):** [`xpay-platform/.planning/ROADMAP.md`](../xpay-platform/.planning/ROADMAP.md).
> This file does **not** duplicate that table. Phase rows, requirements, completion evidence and plan checklists are edited **only** at the platform path (anti dual-source-drift rule).
> **Source of truth — current phase position:** [`xpay-platform/.planning/STATE.md`](../xpay-platform/.planning/STATE.md).
> **Source of truth — decisions:** [`xpay-platform/.planning/DECISIONS-REQUIRED.md`](DECISIONS-REQUIRED.md) (repo-level index) → [`../xpay-platform/.planning/DECISIONS-REQUIRED.md`](../xpay-platform/.planning/DECISIONS-REQUIRED.md).

*Last updated: 2026-12-13 — milestone v1.1 Platform Demo & UAT **shipped** (phases 7–11, REQUIREMENTS 19/19); archived at [`milestones/`](milestones/); platform track unchanged.*

## Milestones

- ✅ **v1.1 Platform Demo & UAT** — Phases 7–11 (shipped 2026-12-13) — archive: [`milestones/v1.1-REQUIREMENTS.md`](milestones/v1.1-REQUIREMENTS.md), [`milestones/v1.1-ROADMAP.md`](milestones/v1.1-ROADMAP.md), entry in [`MILESTONES.md`](MILESTONES.md)
- 📋 **Memory milestone (v1.0)** — Phases 1–6 (legacy; requirements still listed in `PROJECT.md` Active — never formally closed)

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

## Track C — Milestone v1.1: Platform Demo & UAT (phases 7–11) — ✅ SHIPPED 2026-12-13

Repo-root GSD milestone (continues numbering after memory milestone phases 1–6).
Scope and REQ definitions: archived at [`milestones/v1.1-REQUIREMENTS.md`](milestones/v1.1-REQUIREMENTS.md) (19/19 ticked at close).
This track's phase sections below are the phase source of truth **for this track only** (platform 00–13 stays at its path).

**Coverage:** all 19 v1.1 requirements (ENV/UAT/DOC/HELP) mapped exactly once and closed (see MILESTONES.md entry).

**Ordering rationale:** environment + inventory (7) before executing flows (8–9); docs (10) before UI help (11) so help links have targets.

### Phase 7: UAT Framework & Staging

**Goal:** Establish the standard UAT environment (staging URL + local demo reproduction) and inventory step-by-step UAT checklists for every area of xPay.
**Requirements**: ENV-01, ENV-02, ENV-03, UAT-01

**Success Criteria**:
1. Staging URL recorded in docs and reachable, with health check evidence
2. Existing automated gates executed against the target with command + exit code + evidence logged
3. Local demo reproduction steps recorded (hub + simulator + payment-tester)
4. Checklist inventory covers every area with steps, expected result, and evidence columns

**Plans:** 4/4 plans complete

Plans:
- [x] 07-01-PLAN.md — staging UAT environment URL + health evidence + local demo reproduction (docs/UAT-ENV.md)
- [x] 07-02-PLAN.md — automated gate run record with command+exit+output (docs/UAT-GATE-RUNS.md)
- [x] 07-03-PLAN.md — UAT checklist inventory: header + guard + areas 1–6 (docs/UAT-CHECKLIST.md)
- [x] 07-04-PLAN.md — UAT checklist inventory: areas 7–10 + Phase 9 pointer rows (docs/UAT-CHECKLIST.md)

### Phase 8: Core Money Path UAT

**Goal:** Prove the core money path end-to-end on the target environment: create payment, checkout, simulator, API status, refund, signed webhook delivery, operator console walkthrough.
**Requirements**: UAT-02, UAT-03, UAT-04, UAT-05, UAT-06

**Success Criteria**:
1. Create payment → checkout → simulator succeed → `GET /v1/payments/{id}` confirms status
2. Refund reflected on payment amount with ledger evidence
3. Console walkthrough (setup, providers, payments, apps, settings) completes without errors
4. Outbound signed webhook verified by a receiver example; inbound provider webhook verified
5. Merchant completes the demo using only the Thai guide, no agent assistance

### Phase 9: Extended Modules UAT

**Goal:** Cover SDK/examples, connectors, billing modules (subscriptions, disputes, invoices, payouts) and admin surfaces (OIDC, MCP, audit) with per-area checklists.
**Requirements**: UAT-07, UAT-08, UAT-09, UAT-10

**Success Criteria**:
1. SDK/examples checklists pass (Go SDK, JS SDK, api-client, payment-tester, webhook receivers)
2. Every connector has a passing row or an explicitly-reasoned skipped row
3. Subscriptions, disputes, invoices/credit notes, payouts checklists pass
4. OIDC/MCP/audit rows pass or are marked not-configured with reason

### Phase 10: Thai Usage Docs

**Goal:** Write Thai usage summaries for each area of xPay, index them in docs, and link every checklist to its doc section.
**Requirements**: DOC-01, DOC-02, DOC-03

**Success Criteria**:
1. Thai summary exists for each area (steps + expected result + troubleshooting)
2. `/docs` index links every Thai summary
3. Every UAT checklist links its corresponding doc section

### Phase 11: UI Help

**Goal:** Add Thai overview help on the home site and contextual help links in the operator console pointing at the Thai docs.
**Requirements**: HELP-01, HELP-02, HELP-03

**Success Criteria**:
1. Home site shows Thai overview with links to usage docs
2. Console pages show contextual help links (Payments, Providers, Apps, Settings)
3. Link check passes with zero broken links

## Anti-drift rule

This file and the platform files must never both carry a phase table. For any phase's requirements, plans, or evidence, open the cited platform path. If this index and a platform file disagree, the platform file wins and this index is wrong — fix this index, not the platform file. Track C's table is repo-root GSD milestone state (memory + UAT tracks) and is not the platform table — platform phase rows are never edited here.
