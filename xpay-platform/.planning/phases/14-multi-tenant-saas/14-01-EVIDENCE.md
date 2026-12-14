# 14-01 evidence — tenant model, shared-schema isolation, onboarding slice

*Executed 2026-12-10 on `/Volumes/M2_1TB/xdev/xPay-saas`, branch `feat/multi-tenant-saas`
(base `r2-usable` @ `758cc031`, cloned from the fsck-verified mirror
`xPay-backups/xpay-r2-candidate-mirror.git`). Every verdict below carries the
exact command and its exit code. Nothing is marked PASS that was not run.*

## Code delivered

- `xpay-platform/migrations/0004_tenancy.sql` (new) — `tenants`, `tenant_members`,
  `tenant_domains`, `tenant_id` on `wallets`/`deposits`/`withdrawals`/`settlements`/
  `ledger_entries`, system-tenant bootstrap + personal-tenant backfill.
- `crates/xpay-db/src/tenancy.rs` (new) — create/get tenant, memberships,
  default-tenant resolution, member listing; `Database::personal_tenant_id`.
- `crates/xpay-db/src/identity.rs` — activation creates personal tenant + owner
  membership in the same transaction (race-safe via `INSERT OR IGNORE` /
  `ON CONFLICT DO NOTHING` — a plain unique-violation aborts a PostgreSQL
  transaction with 25P02, found and fixed by the concurrency test);
  `WalletRow.tenant_id`, `ActivationResult.tenant_id`; tenant-scoped wallet reads.
- `crates/xpay-db/src/settlement.rs` — `post_settlement(tenant_id, …)` with
  cross-tenant wallet-leg guard, tenant-checked idempotency replay,
  `tenant_id` on settlements/ledger entries; tenant-scoped deposit/withdrawal
  CRUD and user statements.
- `crates/xpay-api/src/auth.rs` — `authenticate` returns
  `(user_id, role, status, tenant_id)`; `X-Tenant-ID` requires active
  membership (else 403), default = first active membership; new routes
  `POST/GET /tenants`, `GET /tenants/{id}/members`.
- `crates/xpay-api/src/routes.rs` — all 11 financial handlers pass the active
  tenant; GraphQL statement/settlement reads tenant-scoped; SSE shows own
  events plus tenant events for non-customer roles only.
- `docs/openapi.yaml` — `/tenants`, `/tenants/{tenant_id}/members` + Tenant /
  TenantMember schemas.

## Deliberate behavior changes vs the pre-tenancy baseline

1. **Cross-tenant reads are 404 (existence hidden), not 403.**
   `auth::tests::customer_cannot_read_other_customers_wallet` was updated from
   `FORBIDDEN` to `NOT_FOUND`: Alice and Carol now live in different personal
   tenants. The same-tenant role denial (403 via `WalletOtherRead`) remains in
   the code path for when tenants are shared (invite flow, 14-02).
2. **`/admin/*` stays platform-global in this increment** (deviation from the
   original 14-01 draft, recorded here): `users.role` is platform RBAC and no
   invite flow exists yet, so tenant-scoping the directory would show operators
   only themselves and break `admin_users_list_rbac` /
   `freeze_user_rbac_negative` without expressing the intended model.
   Tenant-scoped member management ships as `/tenants/{id}/members`; moving the
   admin directory behind membership is 14-02 with the invite flow.
   Residual exposure (recorded, not hidden): platform operators can still list
   the global user directory.

## Gates (commands, exit codes, output)

| # | Gate | Command | Exit | Result |
| --- | --- | --- | --- | --- |
| 1 | fmt | `cargo fmt --all --check` (in `xpay-platform/`) | 0 | no diff output |
| 2 | clippy | `cargo clippy --workspace --all-targets -- -D warnings` | 0 | `Finished 'dev' profile … in 4.68s`, no warnings |
| 3 | SQLite suite | `cargo test --workspace` | 0 | 12 binaries, **59 tests passed, 0 failed** (auth 10, contract 12, db unit 3, db_acceptance 8, ledger 9, tenancy 5, domain 12) |
| 4 | PG serial suite | `XPAY_TEST_PG_URL=postgres://postgres:paymux@127.0.0.1:32814/paymux cargo test -p xpay-db -- --test-threads=1` (QA container `r2-qa-pg`, postgres:17) | 0 | **25 tests passed, 0 failed** — db unit 3, db_acceptance 8 (AC-DB-01…04 + concurrent activation), ledger 9, tenancy 5 (incl. 0004 backfill on PG). Serial rule per platform STATE respected. |
| 5 | compose config | `docker compose -p xpay-saas -f docker-compose.yml -f /tmp/xpay-saas-compose-override.yml config` | 0 | renders `api`, `db` (postgres:17-alpine), `worker` |
| 6 | stack up | `docker compose -p xpay-saas … up -d --build` | 0 | `xpay-saas-db-1` healthy, `xpay-saas-api-1` started, `xpay-saas-worker-1` started (isolated project + volume + host port **18091**; port 18080 belongs to the owner's running stack and 18081 to a `paymux` dev process — both untouched) |
| 7 | health/ready | `curl -s -o /dev/null -w '%{http_code}' http://127.0.0.1:18091/health` and `/ready` | 0 | **200 / 200** |
| 8 | worker | `docker logs xpay-saas-worker-1` | 0 | `stale outbox claims released; polling released=0` every cycle — DB polling, no broker (ADR 0002) |
| 9 | migration on stack | `docker exec xpay-saas-db-1 psql -U xpay -d xpay -c "SELECT version …"` | 0 | versions 1 init, 2 identity, 3 ledger, **4 tenancy** |
| 10 | live E2E smoke (isolated stack, real HTTP) | register→confirm→activate→login→deposits→tenants, two users A/B | 0 | see table below |

### Live smoke results (2026-12-10, `http://127.0.0.1:18091`)

| Check | Expected | Actual |
| --- | --- | --- |
| activate response carries `tenant_id` (`t_…`) and wallet carries it | yes | yes (`t_6d078832-…`, wallet `tenant_id` same) |
| B reads A's deposit | 404, no leak | **404** `{"error":"not found"}` |
| A reads own deposit | 200 | **200** |
| A + `X-Tenant-ID: <B tenant>` | 403 | **403** |
| A + `X-Tenant-ID: nope` | 403 | **403** |
| `POST /tenants` | 201 role=owner | **201** `role=owner` |
| `GET /tenants` after second tenant | 2 | **2** |
| `GET /tenants/{id}/members` (owner) | 200, 1 member | **200**, 1 member |
| same, called by non-member B | 404 | **404** |
| duplicate slug | 409 | **409** `{"error":"resource already exists"}` (file-body request; a shell-escaped one-liner produced a spurious 422 — request-mangling artifact, not app behavior) |
| invalid slug `Bad Slug` | 422 | **422** `slug must be 1..=64 chars of [a-z0-9-]` |

## Test inventory (new/updated)

- `crates/xpay-db/tests/tenancy.rs` (new, 5 tests, both engines):
  activation→personal tenant+owner membership+default resolution; cross-tenant
  deposit/wallet/statement reads hidden; second tenant create/list/duplicate
  slug; cross-tenant settlement guard + key isolation (identical-payload
  replay under another tenant → `IdempotencyConflict`); 0004 backfill on a
  seeded pre-tenancy database (0001–0003 → seed → full migrator).
- `crates/xpay-api/tests/contract.rs` (+3 tests): `X-Tenant-ID` membership
  enforcement (403 non-member/unknown, 200 own), onboarding
  create/list/members/404-foreign/422-slug/409-dup, activation exposes
  `tenant_id`; openapi probes extended to `/tenants*`.
- Updated: `db_acceptance` wallet lookups, `ledger_settlement` fund/provision/
  post/ statement helpers now tenant-aware; `auth` cross-account wallet test
  → 404 (D10 semantics, commented in place).

## Not run / out of scope here

- k6 load (D08), browser E2E/G19 (no UI change), G09 legacy Go half — unchanged.
- Billing API (14-02, blocked on D10 plan catalog), white-label API (14-03,
  D10 verification method), invite/join flow, per-tenant RBAC, PG row-level
  security (re-open item).
- Nothing committed yet in `xPay-saas` — working tree only (10 modified +
  3 new files, +1017/−163), pending the owner's commit/merge order.
