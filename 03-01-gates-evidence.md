# GSD 03-01 — Cargo gates evidence (task #1, 01a25e01)

Date: 2026-12-10 (run 03:44 UTC)
Worktree: /Users/xpop/.codex/worktrees/xpay-auth-route-contracts/xPay
Branch: codex/xpay-auth-route-contracts
Commit under test: a7bc74c216d130b4d571636b31a17b58f44eb398
  "xpay-platform: wire auth route contracts into OpenAPI and GraphQL (GSD 03-01)"
  parent: 0ddf2b5803b4b6b0991f3c806e710fb0f65a350e (owner merge)
  working tree: clean (git status --short empty — patch fully committed, nothing pending)

Note: cargo is not on PATH in non-login sh; gates run via `source "$HOME/.cargo/env"`
(absolute $HOME/.cargo/bin/cargo also works). The earlier run that reported
"cargo: command not found" was executed from the main checkout by mistake —
this run is from the assigned worktree root.

## Gates (exact commands + output)

1) source "$HOME/.cargo/env" && cargo fmt --all --check --manifest-path xpay-platform/Cargo.toml
   → FMT_EXIT=0 (no output = no diffs)

2) source "$HOME/.cargo/env" && cargo clippy --workspace --all-targets --manifest-path xpay-platform/Cargo.toml -- -D warnings
   → CLIPPY_EXIT=0
   → "Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.69s" (no warnings, -D warnings enforced)

3) source "$HOME/.cargo/env" && cargo test --workspace --manifest-path xpay-platform/Cargo.toml
   → TEST_EXIT=0
   → 8 suites: all "test result: ok"
   → aggregate: passed=51 failed=0
   → contract tests: openapi_declared_paths_exist ... ok / graphql_schema_fields_covered ... ok
   → identity slice reverify: activation_retry_returns_same_wallet ... ok /
     refresh_rotation_and_reuse_detection ... ok /
     customer_cannot_read_other_customers_wallet ... ok / admin_users_list_rbac ... ok

4) YAML parse (optional check, ruby -ryaml since python3 yaml unavailable):
   → YAML_OK auth_paths=/auth/activate,/auth/confirm,/auth/login,/auth/refresh,/auth/register

## Commit
- a7bc74c216d130b4d571636b31a17b58f44eb398 — local only, identity commit, NOT pushed, NOT merged (per task rules).
- Files in commit: xpay-platform/docs/openapi.yaml, xpay-platform/docs/schema.graphql, xpay-platform/crates/xpay-api/tests/contract.rs (exactly the 3 assigned files).

## Not run
- PG serial gate (XPAY_TEST_PG_URL not available in this environment) — SQLite default suite only.

Handed to xpay-qa for independent review + record_qa_pass (do not close XP-GSD-CONTRACTS from this card).
