# ADR 0001 — Rust runtime and settlement boundary

Status: Accepted for the platform foundation.

## Decision

Use a standalone Cargo workspace in this repository. Run an Axum/Tokio API and a Tokio worker as separate processes built from the same workspace. Organize financial behavior into domain modules within the workspace. An independent service requires an ADR that explains its transaction and operational impact.

Keep incoming financial commands on REST. Use GraphQL for authorized queries and SSE for client notifications. Bind authenticated actor and correlation context at the API boundary and pass it to domain commands.

Only settlement can post financial ledger entries. Its database transaction includes idempotency, affected projections, the settlement record and the outbox event. The worker publishes after commit and consumers persist deduplication before acknowledging. A Redis or JetStream outage must leave committed settlements reconstructable from the database.

## Phase 02 entry evidence

- Define local-only configuration, dependency health checks and the migration startup sequence before starting the API or worker.
- Pin the SurrealDB version and storage configuration before testing posting. Use real instances to prove rollback after writes, concurrent debit and allocation, duplicate command replay, and relay recovery after a commit.
- Block financial deployment if the target cannot satisfy those tests. Keep live-money operations disabled by default.
