# Database acceptance harness — SQLite and PostgreSQL

Phase 01 specification of the acceptance harness that Phase 02+ must
implement and run. Scope: **both** storage engines — SQLite (local-demo
default) and PostgreSQL (compatibility target) — with the same test cases on
both.

## Authority and scope

- **Owner decision (2026-12-06, binding; to be formalized as D09 in the
  decision register):** SurrealDB is cut. Storage is SQLite as the
  local-demo default with PostgreSQL compatibility. Redis, NATS/JetStream,
  Kafka and Kubernetes are cut. Outbox delivery becomes **database polling
  — no broker**. The settlement boundary, outbox-after-commit and
  idempotency principles of
  [ADR-0001](adr/0001-rust-runtime-and-settlement-boundary.md) stay; its
  SurrealDB/Redis/JetStream clauses are superseded and marked as such in
  [ADR-0002](adr/0002-storage-backend-sqlite-and-postgresql.md).
- ADR-0001 Phase 02 entry evidence still governs, re-scoped to the two
  engines: "prove rollback after writes, concurrent debit and allocation,
  duplicate command replay, and relay [outbox] recovery after a commit.
  Block financial deployment if the target cannot satisfy those tests.
  Keep live-money operations disabled by default."
- GAP-ANALYSIS (database/ledger row): "XPay has a separate ledger and
  requires its own database acceptance evidence." PayMux's existing SQL
  tests are **not** this evidence.
- Decision register D07 still reads "Pin SurrealDB version/storage
  backend…" — that wording is superseded by the 2026-12-06 owner decision;
  the replacement pinning requirement is §Version pinning below. Reconciling
  D07's row in the register is a register edit, not this document's job.

## Engines and version pinning (requirement)

Every acceptance run records the exact engine versions it exercised. A run
without both recorded versions is incomplete evidence.

| Engine | Role | Pinning requirement | Evidence recorded per run |
| --- | --- | --- | --- |
| **SQLite** | Local-demo default; the engine every developer runs by default | Pin **the SQLite library version that `sqlx` links** by pinning the `sqlx` version (and its `sqlite` feature set) in the workspace `Cargo.toml`. A `sqlx` upgrade that changes the linked SQLite version forces a full harness re-run. Confirm the linkage with `cargo tree -i libsqlite3-sys` (or the equivalent the chosen `sqlx` feature set shows) and the runtime version with `SELECT sqlite_version();` | `sqlx` version from the lockfile, `libsqlite3-sys` resolution, `SELECT sqlite_version()` output, test run command + exit code |
| **PostgreSQL 17** | Compatibility target; the engine that must stay green for production-shaped deployments | Image tag pinned to major **17** in the platform compose file (`postgres:17` — no floating `latest`, no silent major bumps). A major upgrade proposal re-runs the full harness before acceptance | Compose image tag, `SELECT version()` output, test run command + exit code |

Rules:

- **Both engines, every case.** Each named test case below runs against
  SQLite *and* PostgreSQL. An engine-specific failure is a harness finding,
  not an excuse to skip the other engine.
- **Default ≠ compatibility.** SQLite is the demo default; passing only on
  SQLite never satisfies acceptance. Financial deployment requires both
  green (ADR-0001: "Block financial deployment if the target cannot
  satisfy those tests").
- **No version drift inside a cycle.** One lockfile + one compose tag per
  acceptance cycle; changing either restarts the cycle.

## Harness rules

- **Verdicts** follow [QA-PLAN](../../docs/QA-PLAN.md): PASS / FAIL /
  BLOCKED / NOT_APPLICABLE, each non-PASS with a written reason; every
  PASS carries the real command, exit code and output. Never mark PASS from
  a narrower substitute run than the case specifies.
- **Command status:** as of this specification's writing there is no
  `Cargo.toml` and no compose file under `xpay-platform/` (verified by
  `find` during Phase 01 authoring), so the runner command is **TBD in the
  owning phase** (Phase 02 infrastructure), exactly as QA-PLAN words
  not-yet-existing commands. The **test case names below are normative** —
  Phase 02+ implements them under these names.
- **Test case naming convention:** `db_<scenario>_<specific>` as Rust test
  functions, grouped so one harness entry point can run them against either
  engine (engine selected by test config, same assertions both ways).
- **Gate mapping** (QA-PLAN G01–G21 numbering; QA-PLAN records the
  old-G01–G18 ↔ new-G01–G21 mapping — use the gate *names* if numbering is
  ambiguous):
  - migration/idempotent-apply aspects → **G05 Database Migration Tests**
  - whole-process crash/recovery aspect → **G08 Integration Tests**
  - duplicate command replay → **G10 Payment Idempotency** (old G11)
  - concurrent debit/allocation → **G16 Payment Matching** (old G12
    concurrency)
  - outbox duplicate-delivery protection → **G11 Duplicate and Replay
    Protection**

## Test cases Phase 02+ must implement

Status of all cases: **not yet run** — no workspace exists to run them
against. Each row is an obligation, not a result.

### A. Rollback after partial writes

Settlement's transaction writes ledger entries, wallet projections, the
settlement record and the outbox row atomically (ADR-0001). These cases
prove nothing partially lands.

| Test case name | What it must prove | Engine notes |
| --- | --- | --- |
| `db_rollback_after_partial_settlement_writes` | Start a settlement transaction; write ledger entries and projection updates; force a failure **before** the settlement record and outbox row commit (injected constraint error or explicit rollback mid-transaction). Assert: **zero** rows in ledger, projection, settlement and outbox tables for that command; prior balances unchanged; the command may be retried cleanly afterwards. | Both engines. SQLite: prove the single-writer rollback leaves no partial journal state. PostgreSQL: prove atomicity under its transaction semantics. |
| `db_rollback_leaves_no_outbox_row` | A rolled-back command leaves **no** outbox row — outbox rows exist only for committed settlements (outbox-after-commit, ADR-0001; database-polling delivery means a stray row would be polled and published). | Both engines. |
| `db_rollback_after_projection_write_only` | Failure injected **after** projection update but before commit: projections roll back with the same transaction; no rebuild-from-stale-state is needed to recover. | Both engines. |

### B. Concurrent debit / allocation — two writers, one balance

| Test case name | What it must prove | Engine notes |
| --- | --- | --- |
| `db_concurrent_debit_two_writers_one_balance` | Two concurrent writers debit the **same** wallet balance whose funds cover only one of them (or a bounded subset). Assert: final balance is exact and never negative (MASTER-PROMPT §8 "Prevent negative balance"); the set of succeeded debits equals what funds allowed; no lost update; balanced debit/credit pairs per asset. | Both engines. SQLite: writers serialize — assert serialized execution still yields exactly the allowed outcome (no starvation-induced double spend). PostgreSQL: two true parallel connections — assert the same invariant, including under whatever isolation/locking the implementation chooses. |
| `db_concurrent_allocation_two_writers_one_balance` | Two concurrent writers allocate against the same reservable balance/stock (escrow/pool/matching allocation shape). Assert: total allocated ≤ available; no over-allocation (MASTER-PROMPT §12 "Prevent concurrent over-allocation", §14 "Prevent overselling"); reserved/available projections consistent afterwards. | Both engines, same two-writer structure as above. |
| `db_concurrent_debit_vs_settlement_same_balance` | One writer runs a settlement posting while another runs a debit against the same balance. Assert: serializable outcome equivalent to one-then-the-other; both-or-neither per command; projections rebuild to the same totals (§8 rebuildable projections). | Both engines. |

### C. Duplicate command replay

| Test case name | What it must prove | Engine notes |
| --- | --- | --- |
| `db_duplicate_command_replay_single_posting` | Submit the same financial command twice with the same idempotency key (MASTER-PROMPT §25 idempotency; ADR-0001 persisted idempotency). Assert: the second call returns the **first** result and posts exactly **one** settlement — one ledger posting, one settlement record, one outbox row. | Both engines. |
| `db_concurrent_duplicate_command_same_idempotency_key` | Two in-flight submissions share one idempotency key. Assert: exactly one posting wins; the loser observes the winner's result or a defined conflict — never a second posting. | Both engines; this is the race that plain sequential replay does not cover. |
| `db_duplicate_command_replay_after_commit_visibility` | Replay arriving **after** the first command fully committed (idempotency row visible) still returns the stored outcome with no new writes. | Both engines. |

### D. Outbox recovery after crash (database polling, no broker)

Owner decision: outbox delivery is database polling — the worker polls the
outbox table; there is no JetStream/Redis relay (both cut). ADR-0001's
intent survives: committed settlements must be reconstructable and
deliverable from the database alone, and consumers persist deduplication
before acknowledging.

| Test case name | What it must prove | Engine notes |
| --- | --- | --- |
| `db_outbox_recovery_after_crash_delivers_once` | Commit a settlement with its outbox row; crash/kill the polling worker **before** delivery (simulated by dropping the worker task/process between commit and poll); restart a fresh worker. Assert: the committed event is eventually polled and delivered **exactly once**; a redelivery after a crash *between* delivery and ack is deduplicated downstream (consumer dedup persisted before ack, ADR-0001); ledger/settlement state reconstructable from the database with no broker present. | Both engines. The polling query must be exercised against each engine's locking/visibility semantics (e.g., claim-and-mark-delivered must not double-claim under two pollers — see next case). |
| `db_outbox_poll_two_workers_no_double_delivery` | Two poller workers run concurrently against one outbox table. Assert: each outbox row is delivered at most once (claim is atomic on both engines). | Both engines; on SQLite this proves the claim serializes; on PostgreSQL it proves no double-claim under parallel pollers. |
| `db_outbox_no_row_without_commit` | Uncommitted/rolled-back work never becomes a pollable outbox row (companion to `db_rollback_leaves_no_outbox_row`, asserted through the **poller's** view). | Both engines. |

### E. Version-pinning enforcement (supports the pinning requirement)

| Test case name | What it must prove | Engine notes |
| --- | --- | --- |
| `db_pinned_engine_versions_match_expected` | At harness startup, record `sqlite_version()` (SQLite runs) and `SELECT version()` (PostgreSQL runs) and assert they match the versions pinned for this cycle (lockfile-linked SQLite; PostgreSQL 17.x in compose). A mismatch fails the run — drift is a finding, not a footnote. | Per engine; emits the evidence row the pinning table above requires. |

## Acceptance criteria

1. All cases in sections A–E run on **both** engines with PASS verdicts and
   recorded commands, exit codes and version evidence.
2. No case passes on a substitute: the named case is the check; a narrower
   run is reported as what it is.
3. These results are the database acceptance evidence GAP-ANALYSIS says
   XPay requires for its own ledger, plus ADR-0001's Phase 02 entry
   evidence re-scoped to SQLite + PostgreSQL.
4. Until 1–3 hold: financial posting stays gated, live money stays disabled
   by default (ADR-0001; MASTER-PROMPT §37), and real-money deployment is
   blocked.
