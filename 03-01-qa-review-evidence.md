# GSD 03-01 — QA independent review evidence (xpay-qa, task #4)

Date: 2026-12-10 (03:50–03:57 UTC)
Reviewer: xpay-qa (independent re-verification after Owner merge 0ddf2b58)
Worktree: /Users/xpop/.codex/worktrees/xpay-auth-route-contracts/xPay (gitdir /private/tmp/xpay-r2-candidate/.git/worktrees/xPay1)
Branch: codex/xpay-auth-route-contracts
Commit under test: a7bc74c216d130b4d571636b31a17b58f44eb398
  parent: 0ddf2b5803b4b6b0991f3c806e710fb0f65a350e (Owner merge; f332e552 ∈ HEAD verified via merge-base --is-ancestor)
  author/committer: xpop <pcomthai@gmail.com>, no trailers (repo identity rule OK)
  working tree: clean (git status --short empty)

## 1. Scope check

- `git show --stat a7bc74c2` → exactly 3 files, +413/−7:
  - xpay-platform/docs/openapi.yaml (+377)
  - xpay-platform/docs/schema.graphql (+32/−7)
  - xpay-platform/crates/xpay-api/tests/contract.rs (+11)
- Workspace copies `03-01-contract-patch/{openapi.yaml,schema.graphql,contract.rs}` diff-identical to the committed versions (OPENAPI_IDENTICAL / SCHEMA_IDENTICAL / CONTRACT_IDENTICAL, exit 0).

## 2. Deep contract audit vs implementation (auth.rs / routes.rs / xpay-domain)

Every claim in the handoff checked against source (read from the worktree):

- Status codes match auth.rs exactly:
  - register: 201 / 403 (role-on-register) / 409 (unique email) / 422 (short password, unknown role) ✓
  - confirm: 200 / 401 (InvalidToken) / 409 (InvalidUserState) ✓
  - activate: 201 first_activation=true / 200 retry first_activation=false + same wallet_id / 401 / 409 ✓ (handler builds status from result.first_activation; test activation_retry_returns_same_wallet asserts both)
  - login: 200 / 401 identical "invalid credentials" for unknown email + bad password (no enumeration) / 403 !can_login ✓
  - refresh: 200 rotation / 401 invalid+reuse (family revoked) / 403 !can_login ✓
- Enums match xpay-domain/identity.rs:
  - UserStatus as_str: pending_confirmation | confirmed | active | frozen; can_login = Active only ✓ (matches OpenAPI User.status enum and login/refresh 403 semantics)
  - Role: customer | operator | finance | auditor ✓ (matches RegisterRequest.role + User.role enums)
- bearerAuth corrected JWT → opaque: auth.rs issue_access_token stores random 32-hex under purpose `access`, hash_token = SHA-256, ACCESS_TTL_SECONDS = 900 ✓. `expires_in: 900` matches.
- Schemas vs handlers: RegisterRequest {email,password required; display_name,role optional} ✓; TokenRequest {token} shared by confirm+activate ✓; ActivationResponse required [user_id,wallet_id,first_activation] + nullable wallet ✓; LoginRequest/RefreshRequest ✓; TokenResponse required [access_token,refresh_token,token_type,expires_in,user] with token_type enum [Bearer] ✓ (LoginResponse serializes exactly these fields); User required [id,email,status,role,created_at] with nullable confirmed_at/activated_at ✓ (UserView).
- register role gate order in auth.rs (unknown-role 403 before 422 password check) is compatible with the documented responses ✓.
- GraphQL: directive @auth + @requires(permission) declared and applied to all 3 Query root fields; no Mutation type (ADR-0001) preserved; handler graphql() authenticates every request (401 without bearer, verified by sse/graphql tests) and enforces object-level scoping (transactionHistory filtered to caller, settlementStatus owner/admin/audit) ✓. Permission names cited (WalletOtherRead, AuditRead, UserAdminRead) exist in xpay-domain ✓.
- contract.rs: openapi_declared_paths_exist now contains-checks + HTTP-probes all five POST /auth/* paths (must not 404) ✓.

## 3. Gates re-run by the reviewer (exact commands + results)

All commands from worktree root; cargo via `source "$HOME/.cargo/env"`:

1. `ruby -ryaml -e 'YAML.load_file("xpay-platform/docs/openapi.yaml")'` → YAML_OK, exit 0
2. `cargo fmt --all --check --manifest-path xpay-platform/Cargo.toml` → FMT_EXIT=0 (no output)
3. `cargo clippy --workspace --all-targets --manifest-path xpay-platform/Cargo.toml -- -D warnings` → CLIPPY_EXIT=0 ("Finished dev profile in 0.79s", no warnings)
4. `cargo test --workspace --manifest-path xpay-platform/Cargo.toml` → **TEST_EXIT=0**, 11 suites all `test result: ok`, **AGG passed=51 failed=0**

Key test names observed in the reviewer's own run (log /tmp/qa-03-01-test.log):
- openapi_declared_paths_exist ... ok
- graphql_schema_fields_covered ... ok
- auth::tests::activation_retry_returns_same_wallet ... ok
- auth::tests::refresh_rotation_and_reuse_detection ... ok
- auth::tests::customer_cannot_read_other_customers_wallet ... ok
- auth::tests::admin_users_list_rbac ... ok
- auth::tests::freeze_user_rbac_negative ... ok
- auth::tests::login_before_activation_rejected ... ok
- identity slice: xpay-domain identity RBAC ×6 + xpay-db ledger_settlement ×9 + db_acceptance ... all ok (51 total)

→ Identity slice re-verified after the contract change: PASS.

## 4. Not run (reported as not run, never PASS)

- PG serial gate `XPAY_TEST_PG_URL=… cargo test -p xpay-db -- --test-threads=1`: XPAY_TEST_PG_URL not available in this environment — NOT RUN.
- Legacy Go gates (G02-go-vet/G03-go-test-legacy): untouched by this 3-file docs+test diff, out of scope — NOT RUN.
- No push/merge performed (task rule); commit stays local.

## 5. Verdict

**QA PASS** — the delivered contract patch is accurate against the implementation, scoped to the 3 assigned files, and all runnable gates are green on the reviewer's own re-run.
record_qa_pass called for attempt 3 (handoff commit a7bc74c2, base 0ddf2b58).
