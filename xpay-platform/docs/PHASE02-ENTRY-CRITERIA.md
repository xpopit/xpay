# Phase 02 entry criteria

Status: in force. Consolidates the `## Phase 02 entry evidence` checklist of
`docs/adr/0001-rust-runtime-and-settlement-boundary.md` and the acceptance/gate clauses of
`docs/adr/0002-storage-backend-sqlite-and-postgresql.md`, written for the owner decision of
2026-12-06 (SurrealDB, Redis, NATS/JetStream, Kafka and Kubernetes cut; SQLite default with
PostgreSQL compatibility; outbox delivery by database polling).

Scope: the Rust workspace's API and worker. Phase 02 infrastructure work starts against this
checklist; financial (real-money) deployment stays blocked until every item below is evidenced
on the chosen backend.

## 1. Local-only configuration

- [ ] Defaults are local-only: embedded SQLite file for the demo default, no remote hosts and
      no broker endpoints (the stack has no broker).
- [ ] Backend selection (`sqlite` | `postgres`) is configuration-driven; default is `sqlite`.
- [ ] PostgreSQL settings, if used, come from local environment only.
- [ ] No secrets, credentials or connection strings committed; local env files stay untracked.

Source: `docs/adr/0001-rust-runtime-and-settlement-boundary.md` § `## Phase 02 entry evidence`,
bullet 1; `docs/adr/0002-storage-backend-sqlite-and-postgresql.md` § `## Decision`.

## 2. Dependency health checks

- [ ] Startup fails fast when the configured engine is unusable — SQLite file path not
      writable, PostgreSQL unreachable or below the pinned version.
- [ ] Pinned versions recorded for SQLite, PostgreSQL and `sqlx`.
- [ ] Health endpoint reports engine and migration state.

Source: `docs/adr/0001-rust-runtime-and-settlement-boundary.md` § `## Phase 02 entry evidence`,
bullet 1; version pinning re-scoped from SurrealDB by
`docs/adr/0002-storage-backend-sqlite-and-postgresql.md` § `## ADR 0001 clauses superseded by this ADR`.

## 3. Migration startup sequence

- [ ] Migrations apply **before** the API or worker accept traffic; the startup order is
      documented and enforced.
- [ ] Re-running migrations is idempotent.
- [ ] A schema/version mismatch blocks startup rather than serving requests.

Source: `docs/adr/0001-rust-runtime-and-settlement-boundary.md` § `## Phase 02 entry evidence`,
bullet 1.

## 4. Real money disabled by default

- [ ] Live-money operations, game wagering and unapproved commission policies are disabled by
      default; enabling them is an explicit, separate configuration step.
- [ ] Demo/SQLite runs cannot silently become real-money runs.

Source: `docs/adr/0001-rust-runtime-and-settlement-boundary.md` § `## Phase 02 entry evidence`,
bullet 3; `docs/ARCHITECTURE.md` § `## Delivery constraints`.

## 5. Database acceptance tests — both engines

Each test runs against **both** SQLite (embedded file) and PostgreSQL (server instance).
Definitions and assertions: `docs/adr/0002-storage-backend-sqlite-and-postgresql.md` §
`## Database acceptance criteria — executed against BOTH engines`.

| ID | Test | SQLite evidence | PostgreSQL evidence |
| --- | --- | --- | --- |
| AC-DB-01 | Rollback after writes | not run | not run |
| AC-DB-02 | Concurrent debit and allocation | not run | not run |
| AC-DB-03 | Duplicate command replay | not run | not run |
| AC-DB-04 | Outbox recovery after commit | not run | not run |

Source: `docs/adr/0001-rust-runtime-and-settlement-boundary.md` § `## Phase 02 entry evidence`,
bullet 2 (the four proofs, re-scoped from SurrealDB to SQLite + PostgreSQL); harness re-scoped
by `.planning/phases/01-architecture/01-01-PLAN.md` ("Superseded (2026-12-06 owner decision,
pending D09): SurrealDB is cut from the stack — re-scope this harness to SQLite + PostgreSQL").

The evidence cells are "not run" because Phase 02 has not created the Rust workspace yet —
`xpay-platform/` currently contains only `docs/` and `.planning/`. Each cell is filled with
the test run's result when the harness exists.

## Deployment gate

- [ ] Financial deployment is blocked while any row in section 5 is "not run" or failing on
      the backend chosen for that deployment.
- [ ] The gate is recorded as passing only with test output for **both** engines.

Source: `docs/adr/0001-rust-runtime-and-settlement-boundary.md` § `## Phase 02 entry evidence`,
bullet 3; `docs/adr/0002-storage-backend-sqlite-and-postgresql.md` § `## Deployment gate`.

## References

- `docs/adr/0001-rust-runtime-and-settlement-boundary.md`
- `docs/adr/0002-storage-backend-sqlite-and-postgresql.md`
- `.planning/phases/01-architecture/01-01-PLAN.md`
- `docs/ARCHITECTURE.md`
- `docs/DECISIONS-REQUIRED.md`
