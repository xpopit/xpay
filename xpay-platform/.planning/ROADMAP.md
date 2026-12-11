# Roadmap

| Phase | Goal | Requirements | Completion evidence |
| --- | --- | --- | --- |
| 00 | Repository Audit | AUD-01, QA-01 | Source index, gap analysis, architecture and decisions |
| 01 | Architecture | ARC-01 | ADRs, state machines and API/event contracts |
| 02 | Infrastructure | INF-01 | Healthy local Rust processes and dependency stack |
| 03 | Identity | ID-01 | Activation and wallet initialization verified |
| 04 | Financial Core | FIN-01 | Balanced atomic posting and concurrency evidence |
| 05 | Payment Integration | PAY-01 | Authorized sandbox settlement and reconciliation |
| 06 | P2P and Trading | P2P-01 | Verified escrow, disputes and trading workflows |
| 07 | MLM | REF-01 | Graph integrity and funded approved commission tests |
| 08 | Credit Pool | POOL-01 | Authorized redemptions and liability reconciliation |
| 09 | Research and Game Sandbox | RND-01 | Isolated proof and provider sandbox tests |
| 10 | Customer Web | WEB-01 | Responsive customer flows |
| 11 | Admin Web | ADM-01 | Operator, finance and audit flows |
| 12 | QA | QA-01 | Ordered gates and complete evidence matrix |
| 13 | Deployment | UAT-01 | UAT evidence, runbook and readiness report |
| 14 | Multi-tenant SaaS | SAAS-01, SAAS-02, SAAS-03, SAAS-04 | Tenant isolation proven on both engines; onboarding, billing and white-label slices delivered |

Phase 14 was added by owner decision **D10** (2026-12-10) and is executed **ahead of phases 04–13**: tenant scoping must exist before Financial Core writes tenant-owned tables. **D10 confirmed 2026-12-11** (catalog + DNS TXT final); invite channel = e-mail; all Phase 14 commits merged to `origin/main` @ `4e6ae2ac` and pushed the same day.

## Phase 00 — Repository Audit

**Plans**

- [x] 00-01-PLAN.md — Inventory and inspect baseline evidence
- [x] 00-02-PLAN.md — Produce audit documents and record dependencies

## Phase 01 — Architecture

**Plans**

- [x] 01-01-PLAN.md — Define the Rust architecture foundation

Closed 2026-12-07 — evidence file list and closure narrative in [STATE.md](STATE.md).

## Phase 02 — Infrastructure

**Plans**

- [x] 02-01-PLAN.md — Build the local Rust infrastructure

Checked: the plan's cargo gates (`cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`) all exited 0 on final runs, and stack health passed (compose up, `/health` + `/ready` on the API, worker running and polling the outbox) — full per-gate table with commands and exit codes in [STATE.md](STATE.md). Legacy Go gates (G02-go-vet, G03-go-test-legacy) and the G21 aggregate remain FAIL on a container toolchain mismatch and are recorded there, not hidden by this checkbox.

## Phase 14 — Multi-tenant SaaS

**Plans**

- [x] 14-01-PLAN.md — Tenant model, shared-schema isolation and onboarding slice (SAAS-01, SAAS-02)
- [x] 14-02-PLAN.md — Billing / subscription per tenant (SAAS-03) — provisional D10 catalog
- [x] 14-03-PLAN.md — White-label settings + custom domains (SAAS-04) — provisional D10 DNS TXT method
- [x] 14-04-PLAN.md — Member add/remove (SAAS-02 completion)
- [x] 14-05-PLAN.md — Invite-token flow (invite-link pattern; system delivery = InviteNotifier seam awaiting owner channel)

Delivered 2026-12-10 on branch `feat/multi-tenant-saas` (base: round-2 candidate `r2-usable` @ `758cc031`, which carries the Phase 03 identity + ledger slices). Owner decision D10. Gates green (fmt 0, clippy 0, SQLite 59/59, PG-serial 25/25, isolated stack health 200/200, live E2E smoke as expected) — commands and outputs in [14-01-EVIDENCE.md](phases/14-multi-tenant-saas/14-01-EVIDENCE.md). Two recorded behavior changes: cross-tenant reads are 404 (existence hidden) and `/admin/*` stays platform-global until the 14-02 invite flow (rationale in the evidence file). Plan 05 (invite-token flow) delivered 2026-12-11: token returned once to the inviter, hash-only storage, e-mail-bound redemption with one generic 401, revoke/expiry/double-accept covered; gates fmt 0, clippy 0, SQLite **68/68**, PG-serial **30/30**, stack migrations 1–6, live smoke 9/9 — evidence [14-05-EVIDENCE.md](phases/14-multi-tenant-saas/14-05-EVIDENCE.md). Plans 02/03/04 delivered 2026-12-10 with green gates (fmt 0, clippy 0, SQLite 67/67, PG-serial 30/30, stack health 200/200, live smoke 15/15 + real-DNS failure path) — evidence in [14-02-EVIDENCE.md](phases/14-multi-tenant-saas/14-02-EVIDENCE.md). Billing and white-label are working APIs now, on **provisional** D10 values (catalog: free/pro ฿999/business ฿2,999; verify: DNS TXT) awaiting owner confirmation; invite-token flow and invoice issuance remain later waits.
