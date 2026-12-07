# Decisions required

Canonical owner register for the platform. **Kept in sync with [`../docs/DECISIONS-REQUIRED.md`](../docs/DECISIONS-REQUIRED.md)** — if the two ever disagree, that file (the canonical owner register named by the repo-level index) wins and this file is wrong: fix this file.

| ID | Decision or evidence | Blocks |
| --- | --- | --- |
| D01 | Confirm applicable versions of both located AutoPeer manuals, supply sandbox access and approve final payment verification rules | AutoPeer implementation and provider E2E |
| D02 | Approve asset currencies, atomic precision, issuance, transfer, conversion and redeemability policies | Asset policy and enabled financial flows |
| D03 | Define whether 0.03 is a price, rate, fixed fee or percentage and provide its units | Cross-team trading pricing |
| D04 | Approve referral tree policy, sponsor changes, voluntary buyback limits, commission eligibility and funded caps | Affected MLM and commission operations |
| D05 | Identify authorized game provider sandbox, permitted credits and eligibility rules | Game adapter acceptance and wagering enablement |
| D06 | Approve evidence for jurisdiction, payments, MLM, AML/KYC, gaming and real-money enablement | Production enablement |
| D07 | **Resolved-by-D09 for version pinning** (2026-12-06 owner decision, formalized here 2026-12-07): the storage pin is now **SQLite via sqlx + PostgreSQL 17** — there is no SurrealDB version to pin. Remaining scope of the original row — demonstrate conflict, rollback and recovery guarantees — stands, re-scoped to AC-DB-01…AC-DB-04 executed against **both** engines per [ADR 0002](../docs/adr/0002-storage-backend-sqlite-and-postgresql.md) and [DATABASE-ACCEPTANCE](../docs/DATABASE-ACCEPTANCE.md) | Financial posting deployment (rollback/recovery evidence still outstanding) |
| D08 | Approve k6 thresholds and representative UAT capacity before test execution | Performance acceptance |
| D09 | **Owner cut, decided 2026-12-06, formalized 2026-12-07:** SurrealDB, Redis, NATS/JetStream, Kafka and Kubernetes are cut from the stack. Storage = **SQLite (demo default) + PostgreSQL (compatibility)** through sqlx; outbox delivery = database polling, no broker. **Supersedes parts of D07 and ADR-0001's storage clauses** — recorded in [ADR 0002](../docs/adr/0002-storage-backend-sqlite-and-postgresql.md), which quotes the superseded text. **Re-open if scale demands a broker** | None — no blocker; re-open condition: sustained scale/throughput that database polling cannot meet |

Approved choices are Rust/Axum/Tokio, the existing repository with a standalone project directory, sandbox-first integration and responsive web only. The meaning of 0.03 remains open.

Numbering note (2026-12-07, recorded not resolved): the current brief's QA pipeline is G01–G21 (canonical list and old↔new mapping in `../../docs/QA-PLAN.md`); Phase 00-era records still cite the older G01–G18 range (MASTER-PROMPT §31, REQUIREMENTS QA-01, GAP-ANALYSIS) — reconcile those citations when this register is next amended.
