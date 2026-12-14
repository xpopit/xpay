# 14-02/03/04 evidence — billing, white-label, member sharing

*Executed 2026-12-10 on `/Volumes/M2_1TB/xdev/xPay-saas`, branch
`feat/multi-tenant-saas` (on top of increment 1 `b17dba22`). Companion to
[14-01-EVIDENCE.md](14-01-EVIDENCE.md). Commands + exit codes below; nothing
marked PASS that was not run.*

## D10 sub-items: asked, provisional values implemented

The catalog/metrics/verification questions were put to the owner in-session;
**no answer was given**, so per the plans the recommended values were
implemented as **provisional, pending confirmation** (D10 row keeps the
sub-items open; swapping values is a constant-block change):

- Catalog: **free** ฿0 (100 deposits + 100 withdrawals/month) · **pro**
  ฿999/month = 99 900 satang (10 000 + 10 000) · **business** ฿2 999/month =
  299 900 satang (1 000 000 + 1 000 000). Metrics metered per tenant per
  `YYYY-MM`: `deposits_count`, `deposits_volume`, `withdrawals_count`,
  `withdrawals_volume`.
- Custom-domain verification: **DNS TXT** `_xpay-verify.<domain>` =
  `xpay-verify=<token>` (real lookup behind an injectable `TxtResolver`;
  system impl = hickory-resolver).

## Code delivered (plans 02, 03, 04)

- `migrations/0005_billing.sql` — `billing_usage`, `billing_plan_changes`,
  `tenant_domains.verification_token`.
- `xpay-db/src/billing.rs` (new) — `PLANS` catalog, `current_period_ym`,
  `get_usage`, race-safe UPSERT `bump_usage` (+ PG arm), `quota_limit`,
  `set_tenant_plan` (tx + audit), `list_plan_changes`.
- `xpay-db/src/settlement.rs` — `create_deposit`/`create_withdrawal` now run
  **one transaction**: count bump (row lock → race-safe quota check) →
  insert → volume bump; over-quota rolls back and writes nothing
  (`DomainError::QuotaExceeded` → **HTTP 402**).
- `xpay-db/src/tenancy.rs` — `add_member` (active-user check, role ∈
  owner/admin/member), `remove_member` (last-owner → `LastOwner` 409),
  domain CRUD + idempotent `mark_domain_verified`.
- `xpay-api/src/billing.rs` (new) — `GET/PUT /billing/plan`,
  `GET /billing/usage`, `GET /billing/invoice-preview` (fee + metered lines;
  preview only, no capture — D06).
- `xpay-api/src/tenancy.rs` (new) — `GET/PATCH /tenants/{id}` (white-label
  settings with validation: http(s) logo, `light|dark`, `#rrggbb`, e-mail),
  member add/remove, domain claim/list/verify/delete; `TxtResolver` trait +
  `SystemTxtResolver` (hickory) + `UnavailableTxtResolver` fail-closed.
- `AppState` gained the injectable resolver; `app_with_resolver` for tests;
  error mapping: `QuotaExceeded`→402, `LastOwner`→409, `InvalidConfig`→422
  (the last one found by the live smoke: a bad amount/role previously
  surfaced as 500).
- `docs/openapi.yaml` — 18 paths total: + `/billing/*` (3),
  `/tenants/{tenant_id}` (GET/PATCH), members POST/DELETE, domains
  GET/POST/DELETE + `/verify`, `TenantId` parameter, billing schemas.

## Tests

- `xpay-db/tests/billing.rs` (new, 5, both engines): catalog shape and
  ordering; plan change persists + exactly one audit row + unknown plan
  rejected; money paths meter count/volume tenant-scoped (other tenant sees
  0, unknown period 0); quota rejection at the limit writes nothing (no
  counter bump, no deposit row) while the other metric still works;
  `quota_limit` follows plan upgrades, volume unbounded.
- `xpay-api/tests/contract.rs` (12 → **15**): member add shares access
  (B reads A's deposit under A's tenant **200**, default tenant still 404,
  removal revokes, dup 409, ghost e-mail 404, member-delete 403, last-owner
  409 — operator-role member for the read because customer RBAC still
  denies cross-account, covered by the existing customer test); billing
  (catalog 3, switch 200, invoice total 99 900, unknown plan 422, non-member
  403, member-role 403, seeded quota → **402**, withdrawal metering
  visible); white-label + domains (settings merge/validation 422s,
  non-member 404 / member 403, claim → expected TXT, verify-before-record
  409 → stub record → 200 → idempotent re-verify, cross-tenant claim 409,
  invalid domain 422, list/delete gating); openapi probes extended to all
  new paths.

## Gates (commands, exit codes)

| # | Gate | Command | Exit | Result |
| --- | --- | --- | --- | --- |
| 1 | fmt | `cargo fmt --all --check` | **0** | no diff |
| 2 | clippy | `cargo clippy --workspace --all-targets -- -D warnings` | **0** | `Finished 'dev' profile … in 2.00s`, no warnings |
| 3 | SQLite | `cargo test --workspace` | **0** | **13 binaries, 67 tests passed, 0 failed** (auth 10, contract 15, db unit 3, billing 5, db_acceptance 8, ledger 9, tenancy 5, domain 12) |
| 4 | PG serial | `XPAY_TEST_PG_URL=…@127.0.0.1:32814/paymux cargo test -p xpay-db -- --test-threads=1` | **0** | **30 tests passed** (db unit 3, billing 5, db_acceptance 8, ledger 9, tenancy 5) on PostgreSQL 17 — billing/quota/backfill exercised on PG too |
| 5 | compose | `docker compose -p xpay-saas … build && up -d` | **0** | images rebuilt with 0005 + new routes; `health=200 ready=200`; `_sqlx_migrations` = **1,2,3,4,5** |
| 6 | live smoke | real HTTP against `http://127.0.0.1:18091` (see below) | **0** | 15/15 checks as expected |

### Live smoke (2026-12-10, isolated stack, PostgreSQL backend)

| Check | Expected | Actual |
| --- | --- | --- |
| bad amount `abc` → deposit | 422 | **422** (was 500 — fixed this cycle) |
| `PUT /billing/plan` pro | 200, plan=pro | **200**, `plan=pro` |
| invoice preview after pro | total 99900 | **99900** |
| unknown plan | 422 | **422** |
| `POST /tenants/{id}/members` | 201 | **201** |
| duplicate member | 409 | **409** |
| B default-tenant read of A's deposit | 404 | **404** |
| B member + header read (customer role) | 403 (RBAC) | **403** |
| member deletes self | 403 | **403** |
| owner removes member | 200 | **200** |
| after removal (header) | 403 | **403** |
| remove last owner | 409 | **409** |
| invalid tenant role `operator` | 422 | **422** |
| usage after one deposit | count 1 | **1** |
| settings PATCH (name+theme) | 200 persisted | **200**, name/theme returned |
| domain claim | 201 + TXT name | **201**, `_xpay-verify.<domain>` |
| verify with no record | 409 | **409** with the **real DNS resolver's NXDOMAIN error** (`proto error: no records found for Query …`) — proves the system-resolver path executes live, not a stub |

Earlier smoke (same stack, pre-rebuild): settings PATCH 200 with merged
`theme=dark`; migrations 1–5 present.

## Not run / out of scope (unchanged)

- k6 (D08), browser E2E/G19 (no UI change), legacy Go half — unchanged.
- Real-DNS **success** path (a domain actually publishing the TXT record)
  — not CI-testable; logic covered by the stub, live failure path covered
  above.
- Invoice issuance/payment capture (D06), invite-token delivery (owner
  channel decision), PG row-level security — recorded waits.

## Status after this cycle

- Plans 14-02 (SAAS-03), 14-03 (SAAS-04), 14-04 (SAAS-02 completion) all
  delivered with green gates → all four D10 scope items now have working,
  tested APIs (billing and white-label no longer schema placeholders).
- Remaining for D10: owner **confirmation** of the provisional catalog and
  verification method (swap = constant change); invite-token flow; invoice
  issuance post-D06.
