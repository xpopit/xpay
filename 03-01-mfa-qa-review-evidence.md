# GSD 03-01 — QA independent review: MFA commit 509b8c18

Reviewer: xpay-qa (รันเองทั้งหมด) · Date: 2026-12-10 12:39 +07
Task: T-009-7c88 review (id 01a25e75-8360-74ed-8126-6e0d3460bd09)
Verdict: **PASS**

## Deliverable under review

- Commit: 509b8c18801057209352737d4e539d5d2f90fd06 on `codex/xpay-mfa`, parent a7bc74c2 (identity slice + auth contracts)
- Worktree: /Users/xpop/.codex/worktrees/xpay-mfa/xPay — clean, local only (no push/merge)

## 1. Scope (step 1)

`git show --stat 509b8c18` → exactly 12 files, +1192/−4, ALL under `xpay-platform/`:

| file | delta |
| --- | --- |
| Cargo.lock | +4 |
| Cargo.toml (workspace) | +4 |
| crates/xpay-api/Cargo.toml | +2 |
| crates/xpay-api/src/auth.rs | +392 |
| crates/xpay-api/tests/contract.rs | +7 |
| crates/xpay-db/src/lib.rs | +3 |
| crates/xpay-db/src/mfa.rs | +327 |
| crates/xpay-domain/Cargo.toml | +22 |
| crates/xpay-domain/src/lib.rs | +5 |
| crates/xpay-domain/src/mfa.rs | +240 |
| docs/openapi.yaml | +178 |
| migrations/0004_mfa.sql | +32 |

No file outside `xpay-platform/`; connectors/ledger untouched → no scope violation. ✓

## 2. Gates re-run by reviewer (step 2)

All from worktree root, `source "$HOME/.cargo/env"`:

1. `cargo fmt --all --check --manifest-path xpay-platform/Cargo.toml` → **FMT_EXIT=0**
2. `cargo clippy --workspace --all-targets --manifest-path xpay-platform/Cargo.toml -- -D warnings` → **CLIPPY_EXIT=0** (Finished dev profile, no warnings)
3. `cargo test --workspace --manifest-path xpay-platform/Cargo.toml` → **TEST_EXIT=0**, **passed=59 failed=0** (matches executor's report)

Suite breakdown (verbatim `test result: ok` lines):
- xpay_api lib: 12 passed; 0 failed (incl. mfa_enroll_verify_login_and_recovery_codes, mfa_enroll_requires_active_account)
- contract.rs: 9 passed; 0 failed (incl. openapi_declared_paths_exist with the 3 new MFA probes)
- xpay_db lib: 3 passed; 0 failed
- db_acceptance: 8 passed; 0 failed
- ledger_settlement: 9 passed; 0 failed
- xpay_domain: 18 passed; 0 failed (incl. 6 MFA unit tests)
- xpay-worker + 4 doc suites: 0 tests

## 3. Deep audit vs source (step 3)

**TOTP vs RFC 6238 — PASS:**
- HMAC-SHA1, 30 s step, 6 digits, window ±1 (`TOTP_WINDOW = 1`)
- RFC 6238 Appendix B vectors asserted for all 6 timestamps: 59→287082, 1111111109→081804, 1111111111→050471, 1234567890→005924, 2000000000→279037, 20000000000→353130 (8-digit vector mod 10^6 = standard truncation)
- HOTP dynamic truncation correct (offset = last nibble, mask 0x7f, mod 10^6); base32 encode/decode roundtrip matches the RFC secret exactly; ±2 steps rejected; XOR compare without early exit

**Login gating (auth.rs) — PASS:**
- `mfa_login_gate` runs BEFORE `issue_access_token` on every login; only `status == "enabled"` gates (pending does not gate — asserted in test)
- Missing code / wrong 6-digit code / already-used recovery code → 401 `{"error":"mfa code required","mfa":"totp"}` with NO tokens issued (test asserts access_token is null)

**No user enumeration — PASS:**
- The MFA 401 is only reachable AFTER password verification succeeds; unknown email and wrong password both return the identical "invalid credentials" 401 (pre-existing behavior, unchanged)

**Recovery codes — PASS:**
- 10 codes, SHA-256 via `hash_token`, stored hashed; redemption is atomic single-use: `UPDATE … WHERE used_at IS NULL` → reuse gives rows_affected 0 → 401 (test asserts reuse rejected)

**Migration — PASS:** `0004_mfa.sql` is TEXT-only, no engine-specific defaults — same portability pattern as `0002_identity.sql`; PRIMARY KEY + indexes per identity pattern.

**OpenAPI — PASS:** 3 new paths (`/auth/mfa/enroll|verify|disable`) with schemas MfaEnrollResponse/MfaVerifyRequest/MfaDisableRequest/MfaStatusResponse; every documented status code matches the handler (201/401/403, 200/401/409); `LoginRequest.totp_code` optional matches `#[serde(default)]`.

## 4. Identity slice reverify (step 4) — PASS

- activation_retry_returns_same_wallet ... ok
- refresh_rotation_and_reuse_detection ... ok (also re-tested after MFA changes inside mfa_enroll_verify_login_and_recovery_codes)
- admin_users_list_rbac ... ok
- customer_cannot_read_other_customers_wallet ... ok
- login_before_activation_rejected ... ok

## Notes (not blockers)

- `generate_recovery_code` comment says OsRng but code uses `thread_rng` (entropy sufficient; comment inaccurate)
- No rate-limit on login/MFA endpoints — consistent with the existing codebase pattern

## Not run (honest)

- PG serial gate (`XPAY_TEST_PG_URL`): **not-passed** — env mismatch of shared container, not a code issue; not claimed PASS
- record_qa_pass: not called — no target card was specified for the MFA work in this instruction; verdict recorded as task comment per step 5
