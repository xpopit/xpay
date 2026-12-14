# [GSD 03-01] Auth route contracts — Implementation evidence (card 17, reissue)

Date: 2026-12-10
Worktree: /Users/xpop/.codex/worktrees/xpay-auth-route-contracts/xPay
Branch: codex/xpay-auth-route-contracts
Commit: a7bc74c216d130b4d571636b31a17b58f44eb398 (local only — NOT pushed, NOT merged)
Parent: 0ddf2b5803b4b6b0991f3c806e710fb0f65a350e (owner merge of candidate f332e552)

## Changed files (exactly 3, in commit a7bc74c2)

1. `xpay-platform/docs/openapi.yaml`
   - tag `auth`; paths POST `/auth/register`, `/auth/confirm`, `/auth/activate`, `/auth/login`, `/auth/refresh`
   - status codes audited against `crates/xpay-api/src/auth.rs`: register 201/403/409/422; confirm 200/401/409; activate 201 first / 200 idempotent retry (`first_activation`), 401/409; login 200/401/403; refresh 200/401/403
   - schemas: RegisterRequest, RegisterResponse, TokenRequest, ConfirmResponse, ActivationResponse, LoginRequest, RefreshRequest, TokenResponse, User (status enum pending_confirmation|confirmed|active|frozen; role enum customer|operator|finance|auditor)
   - `bearerAuth` corrected: `bearerFormat: JWT` → opaque token reality (SHA-256 hashed, purpose `access`, TTL 900s)
2. `xpay-platform/docs/schema.graphql`
   - directive contract `@auth` + `@requires(permission: String!)` documented and applied to all 3 Query root fields (walletBalances, transactionHistory, settlementStatus)
   - NO Mutation type — ADR-0001 preserved
3. `xpay-platform/crates/xpay-api/tests/contract.rs`
   - `openapi_declared_paths_exist` now contains-checks AND HTTP-probes all five `/auth/*` paths (must not 404)

## Commands & results (re-run 2026-12-10 04:12 UTC, worktree root, cargo env sourced)

| # | Command | Result |
|---|---------|--------|
| 1 | `ruby -ryaml -e 'YAML.load_file("xpay-platform/docs/openapi.yaml")'` | exit 0 — `YAML_OK auth_paths=/auth/activate,/auth/confirm,/auth/login,/auth/refresh,/auth/register` |
| 2 | `cargo fmt --all --check --manifest-path xpay-platform/Cargo.toml` | **FMT_EXIT=0** |
| 3 | `cargo clippy --workspace --all-targets --manifest-path xpay-platform/Cargo.toml -- -D warnings` | **CLIPPY_EXIT=0** (Finished dev profile, no warnings) |
| 4 | `cargo test --workspace --manifest-path xpay-platform/Cargo.toml` | **TEST_EXIT=0** — 11× `test result: ok`, 0× `test result: FAILED`, **passed=51 failed=0** |

PG serial gate (bonus, 04:12 UTC): `XPAY_TEST_PG_URL=postgresql://xpay:xpay@127.0.0.1:15432/xpay cargo test -p xpay-db -- --test-threads=1` → exit 101, 8 failed in `db_acceptance.rs:41` (panic on connect/migrate of shared container — credential/env mismatch of `paymux-staging-db-1`, not a patch regression: patch touches no Rust code, only docs + contract test; SQLite suite is the gate that covers the patch). Recorded as not-passed, never claimed PASS.

## Key test names (identity slice reverified after the contract change)

- `openapi_declared_paths_exist ... ok` (probes all 5 /auth paths)
- `graphql_schema_fields_covered ... ok`
- `auth::tests::activation_retry_returns_same_wallet ... ok`
- `auth::tests::refresh_rotation_and_reuse_detection ... ok`
- `auth::tests::customer_cannot_read_other_customers_wallet ... ok`
- `auth::tests::admin_users_list_rbac ... ok`
- `auth::tests::freeze_user_rbac_negative ... ok`

## Independent QA

xpay-qa reviewed commit a7bc74c2 without touching code: re-ran 4 gates (exit 0), 51/0 tests, audited every status code/enum against auth.rs → **PASS** (evidence: `03-01-qa-review-evidence.md`, attached on card f8359d7e).
Independence on this reissue card: owner = xpay-executor, creator = xpay-lead, reviewer = xpay-qa (did not write the patch) → QA ≠ owner, QA ≠ creator.

## Constraints honored

No push, no merge, no code changes, no other Board card dispatched.
