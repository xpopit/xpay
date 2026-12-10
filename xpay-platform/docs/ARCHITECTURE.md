# XPay Platform architecture

## Approved direction

XPay lives under this directory's parent as a standalone Cargo workspace in the PayMux repository. Cargo manages Rust libraries, an Axum API process and a Tokio worker. The existing application remains independently deployable. Integration with it requires a verified API contract and versioned adapter.

Customer and admin Next.js apps communicate with the API through REST commands, authorized GraphQL queries and SSE updates. REST command contracts preserve an explicit idempotency key for financial operations. Web clients refresh authoritative query results after SSE notifications.

## Transaction boundary

Identity activation must create wallet/account records before successful activation becomes visible. Settlement owns financial posting. The command validates authority, persisted idempotency, state and available balance before writing balanced ledger entries, wallet projections, settlement and transactional outbox atomically. Monetary units use a checked exact representation. Reversals append compensating entries.

The worker delivers committed events by polling the outbox table — there is no broker (owner decision 2026-12-06, [ADR-0002](adr/0002-storage-backend-sqlite-and-postgresql.md)). Durable consumers use persistent deduplication and acknowledge after durable processing. Storage is SQLite as the local-demo default with PostgreSQL compatibility; both engines must pass rollback, concurrent debit, allocation, duplicate posting and recovery tests (AC-DB-01…AC-DB-04) before financial deployment.

## Delivery constraints

Derive AutoPeer contracts from the two reviewed manuals. Gate provider enablement on approved versions, authorized sandbox and verified reconciliation. Game integration still requires its provider documentation. Treat PayMux payment and payout operations as candidates until contract and test evidence establish their applicability. Isolate Go gnark research using synthetic credits. Disable live money, game wagering and unapproved commission policies by default.

Phase 01 details API contracts, ADRs, state machines and the transaction verification plan. Phase 02 creates the workspace and local runtime. The Phase 00 repository inventory establishes the need for new Rust, storage (SQLite/PostgreSQL) and web modules.
