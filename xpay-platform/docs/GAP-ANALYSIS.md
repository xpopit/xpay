# Phase 00 Repository Audit

## Baseline and G01 evidence

A local SQLite FTS5 index processed Git-tracked and nonignored working-tree files, with per-file SHA-256 and a count check for both repositories. The working tree already contained edits and untracked examples. The submodule also had local changes.

| Repository | HEAD | Candidates | Indexed text | Exclusions |
| --- | --- | ---: | ---: | --- |
| xPay | `a53be7cd8269c77087eee30c0656ca2dfdb1ca69` | 1692 | 1663 | 24 binary, 4 secret/runtime, 1 gitlink |
| paymux-thai | `f49ed7b2c0c1383b0bb3a53b4cab405937990e08` | 1688 | 1659 | 25 binary, 4 secret/runtime |

The full-text index was temporary. Search found no AutoPeer or SurrealDB references in the indexed baseline outside the new brief and plan. The repository did not contain either AutoPeer manual. Both manuals were located and read from the connected Drive. Provider credentials and production data were excluded. G01 has local execution evidence. G02–G18 have yet to run.

## Implementation inventory

| Area | PayMux evidence | XPay work |
| --- | --- | --- |
| Runtime | `cmd/paymux`, `internal/server`, `go.mod`, `frontend/package.json` | New Rust workspace, Axum API and worker, Next.js apps |
| Public API | `docs/openapi.yaml`, `docs/api-guide.md`, `internal/httpapi/openapi_test.go` | Define XPay REST and GraphQL contracts |
| Payments and payouts | `/v1/payments`, `/v1/refunds/{id}`, `/v1/payouts`, `internal/payouts`, `docs/provider-verification.md` | Candidate adapters after mapping semantics, references, idempotency and sandbox evidence |
| Webhooks and reconciliation | `docs/webhooks.md`, `internal/inbound`, `internal/outbound`, `internal/recon`, `internal/reconcile` | Establish verified provider-state mapping and XPay exception handling |
| Authentication and audit | `internal/auth`, `internal/authz`, `internal/audit` | XPay identity, wallet initialization, customer/finance roles and maker-checker |
| Database and ledger | `internal/migrations/sqlite`, `internal/migrations/postgres`, `internal/store/schema_test.go`, `0033_ledger_constraints.sql` | Schemafull SurrealDB migrations and prove atomic posting, per-asset debit/credit balance and concurrency on the target backend |
| Wallet compatibility | Exact GET balances, transactions, deposit address and deposits paths are absent from the published PayMux OpenAPI and were not established as existing routes | Define new XPay contracts. Deposit instructions require an authorized integration |
| P2P compatibility | GET/POST offers and orders paths are absent from the published PayMux OpenAPI and were not established as existing routes | Define offers, orders, escrow, payment verification, disputes and settlement |
| AutoPeer | Both manuals document customer and BO operations | Confirm integration version, callbacks, settlement semantics and sandbox access before enabling provider operations |
| Platform domains | No XPay implementation established for asset policies, trading, MLM, buyback, commission, credit pool, research or gaming sandbox | Implement in roadmap order with blocked policy branches disabled |
| Apps and infrastructure | Existing React/Vite dashboard, deploy kit and Go tests belong to PayMux | Responsive Next.js apps, Compose dependencies, JetStream/SSE, observability and ordered XPay QA gates |

The PayMux SQL ledger includes append-only and uniqueness controls for specific payment events. This evidence covers the existing SQL application. XPay has a separate ledger and requires its own database acceptance evidence.

## AutoPeer manual review

- The customer manual documents deposit pending, deposit creation/status, slip upload, withdrawal, transfer cancellation and inbound deposit/withdrawal callbacks. Use documented references to construct an adapter contract. [AutoPeer API Integration Manual](https://drive.google.com/open?id=15QJsm2wX3zKIMczIzM374N3aCD0YDb5a)
- The BO manual documents deposit reporting, transaction information, withdrawal management, timeouts, credit reporting and credit changes. Use reporting for reconciliation and restrict operator mutation paths to separately approved workflows. [AutoPeer BO API Integration Manual](https://drive.google.com/open?id=1YvLH51RSNMM7o12P0leGLN2Tv-B9rWq6)
- Open questions include which provider statuses and amounts are final, how matched transfers and manual withdrawals affect operator credit, and verification of callback authenticity and replay prevention in the approved sandbox. The manuals describe cancellation and timeout states, which require explicit mapping before any hold can be released.
