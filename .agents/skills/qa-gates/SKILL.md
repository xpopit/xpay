---
name: qa-gates
description: >-
  Quick reference for QA gates G01–G21: what each gate checks, the command to
  run when one exists, and the verdict rules (PASS/FAIL/BLOCKED/
  NOT_APPLICABLE). Use when running, reporting, or planning any verification
  in this repository.
---

# QA gates G01–G21 — quick reference

The canonical, phase-mapped gate table is
[docs/QA-PLAN.md](../../../docs/QA-PLAN.md) — this skill is its condensed
quick reference and must stay aligned with it (gate names, numbering,
commands). Numbering is fixed: **G01 through G21 everywhere** — `AGENTS.md`,
`docs/CODING-WORKFLOW.md`, `docs/QA-PLAN.md`, and this skill must agree. Note
that older documents (MASTER-PROMPT §31, REQUIREMENTS QA-01, GAP-ANALYSIS,
xpay-platform STATE) still cite an older G01–G18 range; QA-PLAN records that
discrepancy and the old→new mapping — do not renumber to match them.

## Verdicts

Every gate gets exactly one of four verdicts (definitions from QA-PLAN):

| Verdict | Meaning |
| --- | --- |
| PASS | The gate's command ran to completion with exit code 0 and the expected output. |
| FAIL | The command ran and returned a non-zero exit code or wrong output. |
| BLOCKED | The gate could not run — missing dependency, broken environment, or an upstream FAIL. |
| NOT_APPLICABLE | The gate does not apply to what this cycle touched. |

Every non-PASS verdict needs a written reason. Never mark a gate PASS without
having executed it — quote the command, its exit code, and its output (see
[coding-workflow skill](../coding-workflow/SKILL.md), Evidence rule).

## Environment

- Host `go` works (go1.27.4); host `cargo`/`rustc`, `bun`, and `pnpm` do not.
  Run Rust gates in the `rust:1-bookworm` container, Go gates in
  `golang:1.25-bookworm` (or host go), frontend gates in CI — evidence in
  [.knowledge/verified-cases/README.md](../../../.knowledge/verified-cases/README.md)
  (VC-002) and `.knowledge/failure-patterns/README.md` (FP-001, FP-002).
- Docker 29.4.0 and Compose v5.1.2 are available.

## The gates

Commands below are only ones that exist in this repository today (quoted from
QA-PLAN, which cites `Makefile`, `scripts/ci.sh`, or `frontend/package.json`).
Where no command exists yet: **command TBD in the owning phase** — the owning
phase must add it before that gate can be claimed. Full evidence requirements
and phase mapping live in [docs/QA-PLAN.md](../../../docs/QA-PLAN.md).

| Gate | Checks | Command (exists today) |
| --- | --- | --- |
| G01 Code Index | Inventory and full-text index of both baselines (xPay + paymux-thai) | command TBD — Phase 00's SQLite FTS5 index was temporary; evidence: `xpay-platform/docs/GAP-ANALYSIS.md` (1692 + 1688 candidates at `a53be7c`) |
| G02 Static Analysis | gofmt, vet, static analysis, vulnerability scan; `cargo fmt`/`clippy` once the workspace exists | `bash scripts/ci.sh checks` (gofmt, `go vet ./...`, staticcheck, govulncheck); Rust side TBD — no `Cargo.toml` under `xpay-platform/` yet |
| G03 Unit Tests | Race-enabled Go unit tests; `cargo test --workspace` for the platform once it exists | `make test`, `make test-pg`, `make test-all`, sharded `bash scripts/ci.sh test N/M`; Rust side TBD |
| G04 Domain Logic Tests | Money math, precision, supply/balance, caps and reversal logic | command TBD in the owning phase (Phase 04 Financial Core) |
| G05 Database Migration Tests | Migrations apply cleanly and idempotently on SQLite and PostgreSQL; conflicts and backup/restore | command TBD in the owning phase (platform migrations do not exist yet) |
| G06 API Contract Tests | Registered routes match the published OpenAPI document; no contract drift | `go run ./scripts/apisnap -check` (inside `bash scripts/ci.sh checks`) and `make test PKGS=./internal/httpapi/...`; platform contract command TBD |
| G07 Frontend Validation | TypeScript typecheck, docs-route check, unit tests, production build of the React frontends | `bun run --cwd frontend typecheck`, `check:docs`, `test:frontend`, `build` (inside `bash scripts/ci.sh checks`); run in CI/container — host bun is unavailable (FP-002); platform apps TBD |
| G08 Integration Tests | Whole-process integration: real-binary smoke on SQLite (PostgreSQL when configured); platform API + worker + database together | `bash scripts/ci.sh smoke` → `PAYMUX_SMOKE_SQLITE_ONLY=1 bash scripts/smoke.sh`; platform compose harness TBD (no `xpay-platform/docker-compose.yml` yet) |
| G09 Authentication and Authorization | Login, refresh rotation, MFA, RBAC, object-level access; no IDOR or privilege escalation | `make test PKGS=./internal/auth/...`, `make test PKGS=./internal/authz/...`; platform TBD (Phase 03 Identity) |
| G10 Payment Idempotency | Every money-moving command is keyed; replay returns the first result, never a second posting | `make test PKGS=./internal/httpapi/...`; platform TBD (Phase 04+) |
| G11 Duplicate and Replay Protection | Duplicate notifications, slips, callbacks and replayed signed requests are ignored — never posted twice | `make test` over dedup/signed-callback packages (e.g. `internal/outbound`, `internal/store`); platform ingestion TBD (Phase 05+) |
| G12 Payment State Machine | Deposit/withdrawal transitions legal and atomic; only compensating reversals; no half-states | `make test` (payment state in the package suite); platform `STATE-MACHINES.md` runtime TBD |
| G13 SMS Notification Processing | SMS evidence ingested and parsed as untrusted input (trust rule) | command TBD in the owning phase (Phase 05+) |
| G14 Android Notification Processing | Device-forwarded notifications authenticated (signed enrollment, nonce), deduplicated, unsigned rejected | command TBD in the owning phase (Phase 05+) |
| G15 OCR Slip Processing | OCR amount/reference validated against provider evidence; never trusted alone | command TBD in the owning phase (Phase 05+) |
| G16 Payment Matching | Matching without over-allocation or double-matching under concurrency | command TBD in the owning phase (Phase 05+) |
| G17 Reconciliation | Ledger reconciles against provider statements; mismatches become exceptions; projections rebuildable | `make test PKGS=./internal/reconcile/...`, `make test PKGS=./internal/recon/...`; platform TBD (Phase 05+) |
| G18 Webhook Delivery and Retry | Signed merchant webhook delivery with retries/backoff; retries never duplicate side effects | `bash scripts/ci.sh smoke` (includes a signed webhook) and `make test PKGS=./internal/outbound/...`; platform outbox TBD |
| G19 Browser E2E | End-to-end UI flows against a real backend; platform scope E2E-001–030 (MASTER-PROMPT §34) | `bash scripts/ci.sh browser`, `bun run --cwd frontend test:home`, `bash scripts/ci.sh website`; platform E2E TBD (Phases 10–11) |
| G20 Regression Tests | Full suite after changes: all shards, SQLite + PostgreSQL, redaction check, static analysis — the whole legacy gate | `make ci` or `make test-all`; sharded `bash scripts/ci.sh test N/M`; platform regression TBD |
| G21 Final Verification | Aggregate: every gate above has a recorded verdict with evidence; readiness stated honestly including every non-PASS reason | No single command — the verdict is the aggregate of G01–G20; legacy portion `make ci`, platform portion TBD |

## Run-local aliases

This cycle's execution harness labels some checks with aliased ids
(`G02-fmt`, `G03-cargo-test`, `G06-compose-config`, `G07-frontend`,
`G08-health-ready`, `G08-worker-running`). Those are run-local aliases mapped
onto the canonical gates above — not new gates (QA-PLAN, "Reconciliation with
repository brief"). For example `G06-compose-config` is compose validation
recorded under an alias; canonical G06 is API Contract Tests.

## How to run a gate cycle

1. List the gates in scope for the change (G01–G21; most changes touch a
   handful).
2. Run each in-scope gate with its command; capture command, exit code, and
   output.
3. Assign one of the four verdicts; non-PASS gets a reason.
4. Fix and rerun failures before advancing — never advance on a FAIL.
5. Report the verdict table in the completion summary, including gates marked
   NOT_APPLICABLE or BLOCKED.

If this skill and [docs/QA-PLAN.md](../../../docs/QA-PLAN.md) disagree on
numbering, names, or commands, fix this skill to match the plan.
