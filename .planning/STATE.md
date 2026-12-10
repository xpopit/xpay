# Repository State (repo-wide index)

> **Source of truth — platform phases:** [`xpay-platform/.planning/STATE.md`](../xpay-platform/.planning/STATE.md).
> This file is a repo-wide index only. Platform phase/plan status is recorded **only** in the platform STATE — never here (anti dual-source-drift rule).
> **Source of truth — platform roadmap (phases 00–13):** [`xpay-platform/.planning/ROADMAP.md`](ROADMAP.md) (repo-level index) → [`../xpay-platform/.planning/ROADMAP.md`](../xpay-platform/.planning/ROADMAP.md).
> **Source of truth — decisions:** [`xpay-platform/.planning/DECISIONS-REQUIRED.md`](DECISIONS-REQUIRED.md) (repo-level index) → [`../xpay-platform/.planning/DECISIONS-REQUIRED.md`](../xpay-platform/.planning/DECISIONS-REQUIRED.md).

*Last updated: 2026-12-07 — Phase 01 closed, Phase 02 built (final status for this cycle).*

## Tracks at a glance

| Track | Location | Status this cycle |
| --- | --- | --- |
| Legacy PayMux (Go monolith payment hub) | repo root (`go.mod`, `cmd/`, `internal/`, `connectors/`, `frontend/`) | Healthy; **untouched by this cycle** — maintenance only. Its Go gates (G02-go-vet, G03-go-test-legacy) FAIL this cycle on a container toolchain mismatch, recorded in the platform STATE gate table |
| xpay-platform (new Rust/Axum/Tokio backend) | `xpay-platform/` | Phase 00 done; **Phase 01 closed**; **Phase 02 built — current** (`status: executing`, `current_phase: "02"`) |

## Legacy PayMux

- The legacy Go payment hub is **healthy and untouched by this cycle**: no feature work, no refactors, no migrations — maintenance only (bug fixes, security, CI health) if separately requested.
- Nothing in this cycle's scope (below) modifies legacy code or CI. The documentation written this cycle is repo-level workflow documentation (`AGENTS.md`, `docs/CODING-WORKFLOW.md`, `docs/QA-PLAN.md`, `docs/PAYMENT-INVARIANTS.md`, `.agents/skills/*/SKILL.md`, `.knowledge/*/README.md`) — not legacy source.
- Legacy gate failures this cycle are environmental, not regressions: `golang:1.25-bookworm` runs Go 1.25.14 while root `go.mod` requires ≥ 1.27.4 with `GOTOOLCHAIN=local` (reason and exact commands in the platform STATE).

## xpay-platform

- **Phase 00 (Repository Audit): done** — both plans (00-01, 00-02) checked in [`xpay-platform/.planning/ROADMAP.md`](../xpay-platform/.planning/ROADMAP.md).
- **Phase 01 (Architecture): CLOSED (2026-12-07)** — evidence file list (ARCHITECTURE.md, ADR 0001–0003, STATE-MACHINES, EVENT-CATALOG, openapi.yaml, schema.graphql, AUTOPEER-CROSS-REFERENCE, DATABASE-ACCEPTANCE, PHASE02-ENTRY-CRITERIA) and closure narrative in the platform STATE; plan 01-01 is checked in the platform ROADMAP.
- **Phase 02 (Infrastructure): built — current phase.** Plan 02-01 checked (cargo gates + stack health passed). Full G01–G21 gate table with real commands, exit codes and per-gate reasons for every non-PASS lives in [`xpay-platform/.planning/STATE.md`](../xpay-platform/.planning/STATE.md). Highlights: Rust fmt/clippy/test exit 0; Compose stack up with `/health` + `/ready` green and the worker polling the outbox; legacy Go vet/test and the G21 aggregate FAIL on the Go container toolchain; payment gates G09–G18 NOT_APPLICABLE pending Phase 03–05.
- **Phase 03 (Identity): next.**
- Owner decision of 2026-12-06 is now **formalized as D09** (plus ADR 0002): SurrealDB/Redis/NATS/Kafka/K8s cut; storage = SQLite demo + PostgreSQL compatibility; supersedes D07's SurrealDB framing and ADR-0001's storage clauses. See [DECISIONS-REQUIRED.md](DECISIONS-REQUIRED.md).
- For any finer detail (plan checklists, blockers, verification evidence), read the platform STATE — it is the only authoritative record of platform phase position.

## This cycle's scope — final status

1. **Workflow docs — done:** this repo-level planning set (`.planning/STATE.md`, `.planning/ROADMAP.md`, `.planning/DECISIONS-REQUIRED.md`) plus `AGENTS.md`, `docs/CODING-WORKFLOW.md`, `docs/QA-PLAN.md`, `docs/PAYMENT-INVARIANTS.md`, `docs/security-requirements.md`, `.agents/skills/*/SKILL.md`, `.knowledge/*/README.md`.
2. **Phase 01 close — done:** [`xpay-platform/.planning/phases/01-architecture/01-01-PLAN.md`](../xpay-platform/.planning/phases/01-architecture/01-01-PLAN.md) fully delivered; its SurrealDB harness bullet was re-scoped to SQLite + PostgreSQL per the owner decision (now D09 / ADR 0002) — no SurrealDB infrastructure was built.
3. **Phase 02 build — done:** [`xpay-platform/.planning/phases/02-infrastructure/02-01-PLAN.md`](../xpay-platform/.planning/phases/02-infrastructure/02-01-PLAN.md) checked; stack healthy, cargo gates green; remaining FAILs (legacy Go toolchain, G21 aggregate) recorded with reasons in the platform STATE.

Out of scope this cycle, now next: legacy feature work (still out); platform Phase 03 Identity onward.
