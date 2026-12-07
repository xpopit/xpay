# Repository Roadmap (repo-wide index)

> **Source of truth — platform phase table (00–13):** [`xpay-platform/.planning/ROADMAP.md`](../xpay-platform/.planning/ROADMAP.md).
> This file does **not** duplicate that table. Phase rows, requirements, completion evidence and plan checklists are edited **only** at the platform path (anti dual-source-drift rule).
> **Source of truth — current phase position:** [`xpay-platform/.planning/STATE.md`](../xpay-platform/.planning/STATE.md).
> **Source of truth — decisions:** [`xpay-platform/.planning/DECISIONS-REQUIRED.md`](DECISIONS-REQUIRED.md) (repo-level index) → [`../xpay-platform/.planning/DECISIONS-REQUIRED.md`](../xpay-platform/.planning/DECISIONS-REQUIRED.md).

*Last updated: 2026-12-07 — Phase 01 closed, Phase 02 built.*

## Track A — Legacy PayMux (maintenance)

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

## Anti-drift rule

This file and the platform files must never both carry a phase table. For any phase's requirements, plans, or evidence, open the cited platform path. If this index and a platform file disagree, the platform file wins and this index is wrong — fix this index, not the platform file.
