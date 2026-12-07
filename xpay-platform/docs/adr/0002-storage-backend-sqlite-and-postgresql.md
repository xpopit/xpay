# ADR 0002 — Storage backend: SQLite default and PostgreSQL production-compatible

Status: Accepted. Owner decision of 2026-12-06, binding on this platform.

## Context

ADR 0001 (`docs/adr/0001-rust-runtime-and-settlement-boundary.md`) fixed the settlement
boundary, the after-commit outbox write and command idempotency, but it assumed a specific
infrastructure stack: SurrealDB as the database, Redis for ephemeral functions and JetStream
as the outbox relay. Its `## Phase 02 entry evidence` section requires the team to "Pin the
SurrealDB version and storage configuration before testing posting."

`.planning/phases/01-architecture/01-01-PLAN.md` already carries a supersession note on its
SurrealDB acceptance-harness bullet: *"Superseded (2026-12-06 owner decision, pending D09):
SurrealDB is cut from the stack — re-scope this harness to SQLite + PostgreSQL"*. This ADR is
the record that settles that owner decision and re-scopes the harness.

## Decision

Owner decision, 2026-12-06, binding:

1. **SurrealDB is cut** from the stack.
2. **Redis, NATS/JetStream, Kafka and Kubernetes are cut** from the stack.
3. **Storage is SQLite as the local-demo default, with PostgreSQL compatibility.**
   - **SQLite** — default backend for local development and demo runs. Embedded file
     database; no external service to install, operate or configure.
   - **PostgreSQL** — production-compatible backend. Same logical schema, same migration
     set, same application code path.
   - Both engines are reached through **`sqlx`** in the Rust workspace. The backend is
     selected by local-only configuration. Queries and migrations must stay portable
     across both engines; any engine-specific SQL lives behind a single dialect boundary.
4. **Outbox delivery becomes database polling.** There is no broker. The worker reads
   committed outbox rows from the database and dispatches them. The delivery contract is
   at-least-once plus consumer-side deduplication — the idempotency principle of ADR 0001
   applied to poll-based delivery.
5. **ADR 0001 principles that stay in force:** only settlement can post financial ledger
   entries; the settlement database transaction still includes idempotency, affected
   projections, the settlement record and the outbox row written after commit; monetary
   units use a checked exact representation; reversals append compensating entries; live
   money stays disabled by default.

## ADR 0001 clauses superseded by this ADR

ADR 0001 is **not edited**. This ADR supersedes the clauses below **by reference**, quoting
the sections so the superseded text is unambiguous. Everything in ADR 0001 not quoted here
remains Accepted.

### 1. Section `## Decision` (third paragraph of `docs/adr/0001-rust-runtime-and-settlement-boundary.md`)

> "The worker publishes after commit and consumers persist deduplication before acknowledging.
> A Redis or JetStream outage must leave committed settlements reconstructable from the database."

- **Superseded:** the phrase "The worker publishes after commit" as a *broker publish* — there
  is no broker; delivery is database polling. Also superseded: "A Redis or JetStream outage…" —
  Redis and JetStream do not exist in this stack, so there is no such outage mode to design for.
- **Retained:** the outbox row is still written inside the settlement transaction after commit
  (unchanged from ADR 0001), and consumers still persist deduplication before acknowledging,
  now against poll-based delivery. Committed settlements remain reconstructable from the
  database alone — which polling satisfies by construction.

### 2. Section `## Phase 02 entry evidence` (second bullet)

> "Pin the SurrealDB version and storage configuration before testing posting. Use real
> instances to prove rollback after writes, concurrent debit and allocation, duplicate command
> replay, and relay recovery after a commit."

- **Superseded:** "the SurrealDB version" → pin the **SQLite and PostgreSQL** engine versions
  and the `sqlx` version instead. "Use real instances" → run the acceptance tests against
  **both** engines: a real embedded SQLite file and a real PostgreSQL server instance.
- **Retained and re-scoped:** all four proofs — rollback after writes, concurrent debit and
  allocation, duplicate command replay, and outbox recovery after commit ("relay recovery
  restated for database polling, see AC-DB-04 below).

The first and third bullets of `## Phase 02 entry evidence` (local-only configuration,
dependency health checks, migration startup sequence; block financial deployment and keep
live-money disabled by default) are unchanged and are consolidated in
`docs/PHASE02-ENTRY-CRITERIA.md`.

## Database acceptance criteria — executed against BOTH engines

Each criterion is an automated test. **Every test runs against both engines** — SQLite
(embedded file) and PostgreSQL (server instance) — in the same verification run. Test IDs are
stable so evidence can be cited by name.

| ID | Test | Assertion |
| --- | --- | --- |
| AC-DB-01 | Rollback after writes | Force a failure after ledger entries, wallet projections, the settlement record and the outbox row have been written inside one transaction. Assert the transaction rolls back completely: no partial ledger rows, no projection drift, no settlement row, no outbox row. |
| AC-DB-02 | Concurrent debit and allocation | Fire concurrent debit and allocation commands against the same funded balance. Assert no balance ever goes negative, no update is lost, and the final ledger and projection agree. |
| AC-DB-03 | Duplicate command replay | Replay the same financial command with the same idempotency key — sequentially after success and concurrently with the original. Assert exactly one effect: one settlement, one set of ledger entries, one outbox row. |
| AC-DB-04 | Outbox recovery after commit | Commit a settlement with its outbox row, stop the poller before delivery, restart it. Assert the event is delivered from the database alone, at-least-once, with consumer deduplication preventing a double effect, and that the settlement is reconstructable from the database with no broker present. |

Engine-specific expectations inside the same tests:

- **SQLite** — single-writer semantics. AC-DB-02 proves correct serialization under
  contention (busy timeout / WAL configuration), not parallel writers.
- **PostgreSQL** — AC-DB-02 proves true concurrent transactions with the configured
  isolation level and row locking.

Evidence for all four tests on both engines is recorded before financial deployment.

## Phase 02 entry criteria

Consolidated as a checklist in `docs/PHASE02-ENTRY-CRITERIA.md`:

- local-only configuration,
- dependency health checks,
- migration startup sequence,
- real-money disabled by default,
- AC-DB-01 … AC-DB-04 passing on **both** engines.

## Deployment gate

Financial (real-money) deployment stays **blocked** until AC-DB-01 through AC-DB-04 pass on
the backend chosen for that deployment. Local demo work may proceed on SQLite while the gate
remains closed for financial use. Live-money operations stay disabled by default, per ADR
0001 `## Phase 02 entry evidence` third bullet.

## Consequences and follow-ups (not made by this ADR)

- `docs/ARCHITECTURE.md` has been updated in place (2026-12-07): its transaction-boundary
  paragraph now specifies database-polling outbox delivery with SQLite + PostgreSQL storage
  (AC-DB-01…AC-DB-04), and its delivery-constraints paragraph no longer names SurrealDB
  modules. No document in `docs/` outside ADR 0001 now recommends the cut stack.
- `docs/DECISIONS-REQUIRED.md:11` row **D07** ("Pin SurrealDB version/storage backend and
  demonstrate conflict, rollback and recovery guarantees") is rendered moot by this decision;
  amending the register is a separate change.
- Numbering discrepancy to reconcile when that register is next amended: the supersession
  note in `.planning/phases/01-architecture/01-01-PLAN.md` cites "pending D09", while the
  canonical register carries the SurrealDB row as **D07** and lists only D01–D08.
- NATS and Kafka are cut as named in the owner decision; no replacement broker is evaluated
  in this ADR.

## References

- `docs/adr/0001-rust-runtime-and-settlement-boundary.md` — settlement boundary,
  outbox-after-commit and idempotency; SurrealDB/Redis/JetStream clauses superseded above.
- `.planning/phases/01-architecture/01-01-PLAN.md` — Phase 01 plan; SurrealDB acceptance
  harness bullet marked superseded pending this decision, re-scoped to SQLite + PostgreSQL.
- `docs/PHASE02-ENTRY-CRITERIA.md` — consolidated Phase 02 entry checklist.
- `docs/ARCHITECTURE.md`, `docs/DECISIONS-REQUIRED.md` — documents still naming the cut
  stack (follow-ups listed above).
- Owner decision, 2026-12-06 (binding): SurrealDB cut; Redis, NATS/JetStream, Kafka and
  Kubernetes cut; SQLite local-demo default with PostgreSQL compatibility; outbox delivery
  by database polling; ADR 0001 settlement/idempotency principles retained.
