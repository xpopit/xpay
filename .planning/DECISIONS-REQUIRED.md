# Decisions Required (repo-level index)

> **Source of truth for D01–D09:** [`xpay-platform/.planning/DECISIONS-REQUIRED.md`](../xpay-platform/.planning/DECISIONS-REQUIRED.md).
> That register is kept in sync with the canonical owner register, [`xpay-platform/docs/DECISIONS-REQUIRED.md`](../xpay-platform/docs/DECISIONS-REQUIRED.md) (canonical if the two disagree).
> **Never edit or restate D01–D09 here** — this file is an index only (anti dual-source-drift rule). Update the platform register directly.

*Last updated: 2026-12-07 — D09 formalized.*

## Open decisions D01–D09

Owned by the platform register: [`xpay-platform/.planning/DECISIONS-REQUIRED.md`](../xpay-platform/.planning/DECISIONS-REQUIRED.md). Blocking scope (summarized from that register, not duplicated): AutoPeer manuals/sandbox/payment verification rules (D01), asset currency and precision policy (D02), the meaning of 0.03 (D03), referral/MLM policy (D04), game provider sandbox (D05), jurisdiction/AML/KYC and real-money enablement evidence (D06), k6 thresholds and UAT capacity (D08). **D07 is resolved-by-D09 for version pinning** (storage pin is now SQLite via sqlx + PostgreSQL 17; its rollback/recovery scope stands re-scoped to AC-DB-01…AC-DB-04 on both engines). **D09** — owner cut of SurrealDB/Redis/NATS/Kafka/K8s — is formalized, blocks nothing, and re-opens only if scale demands a broker.

## Owner decision 2026-12-06 — formalized as D09 (2026-12-07)

| Field | Value |
| --- | --- |
| Decided | 2026-12-06 (owner) |
| Decision | **Cut SurrealDB, Redis, NATS/JetStream, Kafka and Kubernetes** from the xpay-platform stack |
| Storage | **SQLite** (demo default) + **PostgreSQL** (compatibility) only, through sqlx; outbox delivery = database polling, no broker |
| Status | **Formalized as D09** in the platform register ([`xpay-platform/.planning/DECISIONS-REQUIRED.md`](../xpay-platform/.planning/DECISIONS-REQUIRED.md) / [`xpay-platform/docs/DECISIONS-REQUIRED.md`](../xpay-platform/docs/DECISIONS-REQUIRED.md)) and recorded in [ADR 0002](../xpay-platform/docs/adr/0002-storage-backend-sqlite-and-postgresql.md), which supersedes parts of D07 and ADR-0001's storage clauses |
| Recorded | 2026-12-07, this repo-level index (formalization confirmed same day) |

Notes:

- D07 has been amended in the platform register: resolved-by-D09 for version pinning (SQLite via sqlx + PostgreSQL 17); rollback/recovery evidence remains, re-scoped per ADR 0002 / DATABASE-ACCEPTANCE.
- D01–D09 stay owned by the platform register; do not duplicate or amend their rows here.

## Status note 2026-12-10 — D10 formalized (multi-tenant SaaS)

- **D10** (owner, 2026-12-10): multi-tenant SaaS on xpay-platform; shared schema + `tenant_id`; scope = tenant model/isolation + onboarding/admin + billing + white-label. Row lives in the platform register (canonical [`xpay-platform/docs/DECISIONS-REQUIRED.md`](../xpay-platform/docs/DECISIONS-REQUIRED.md)); phase 14 / SAAS-01…04 added to the platform REQUIREMENTS and ROADMAP. Open sub-items: billing plan catalog, custom-domain verification method.

## Status note 2026-12-11 — D10 confirmed

- Owner confirmed both D10 sub-items: **catalog** free / pro ฿999 / business ฿2,999 per month with monthly count quotas, and **DNS TXT** `_xpay-verify.<domain>` verification. Both are now final (no code change — values were already implemented and locked by tests). The invite delivery channel was also decided: **e-mail** (InviteNotifier plug point). Push/merge order and candidate merge given the same day — see the platform STATE.

## Status note 2026-12-11 (part 2) — D06 partially answered

- After **twelve** in-session asks the owner answered: **"ปลดออก invoice แบบ demo"** — demo invoice issuance is authorized (invoice numbers, line items from usage/plan, draft→issued→paid(manual), view/download; **no payment link, no real capture**). Full D06 (real-money capture) stays open pending its evidence package. Recorded in the platform register.

## Anti-drift rule

The platform register is the only authoritative decision list. If this index and the platform register disagree, the platform register wins and this index is wrong — fix this index, not the register. This file records only (a) pointers and (b) status notes about decisions formalized there.
