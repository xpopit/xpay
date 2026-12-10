# XPay event catalog

Phase 01 contract-planning draft. The initial event list is derived from the transitions in
[STATE-MACHINES.md](STATE-MACHINES.md); event types that come from a
BLOCKED-PENDING-D01 transition are themselves D01-gated.

## Sources

- [MASTER-PROMPT §23](../../docs/MASTER-PROMPT-XPAY-PLATFORM.md) — outbox/inbox, explicit
  acknowledgments, retry, dead-letter handling, replay, versioning and backpressure;
  "Include event and aggregate IDs and versions, correlation, causation and occurrence time.
  Keep financial state in the database."
- [MASTER-PROMPT §29](../../docs/MASTER-PROMPT-XPAY-PLATFORM.md) — SSE: authenticate
  subscriptions, resume from last event ID, deduplicate, invalidate cached reads.
- [MASTER-PROMPT §10–§14, §22](../../docs/MASTER-PROMPT-XPAY-PLATFORM.md) — the state machines
  these events are derived from (see [STATE-MACHINES.md](STATE-MACHINES.md) for citations per
  transition).
- [ADR-0001](adr/0001-rust-runtime-and-settlement-boundary.md) — outbox written in the
  settlement transaction; worker publishes after commit; consumers persist deduplication
  before acknowledging; committed settlements reconstructable from the database
  (`adr/0001-rust-runtime-and-settlement-boundary.md:11`); correlation context bound at the
  API boundary (`adr/0001-rust-runtime-and-settlement-boundary.md:9`).
- [ARCHITECTURE.md](ARCHITECTURE.md) — REST commands carry an explicit idempotency key
  (`ARCHITECTURE.md:7`); settlement writes ledger, projections, settlement record and outbox
  atomically (`ARCHITECTURE.md:11`).
- [DECISIONS-REQUIRED.md](DECISIONS-REQUIRED.md) — D01 gates provider-dependent events.
- Owner decision 2026-12-06 (binding): SurrealDB/Redis/NATS-JetStream/Kafka/Kubernetes are
  cut; storage is SQLite (local-demo default) with PostgreSQL compatibility; outbox delivery is
  **database polling, no broker**. The ADR-0001 settlement boundary, outbox-after-commit and
  idempotency principles stand; its SurrealDB/Redis/JetStream clauses — and MASTER-PROMPT §23's
  "Durable JetStream subscriptions" — are superseded by
  [ADR-0002](adr/0002-storage-backend-sqlite-and-postgresql.md) (Status: Accepted), which
  quotes the superseded ADR-0001 clauses clause by clause.

## Event envelope

Every event delivered on the stream or over SSE carries this envelope (field list from
MASTER-PROMPT §23):

| Field | Type | Description |
| --- | --- | --- |
| `id` | UUIDv7 string | Globally unique event id. This is the consumer deduplication key. |
| `type` | string | Event type, e.g. `deposit.completed` (see naming convention). |
| `aggregate_id` | string | Id of the aggregate whose state changed (deposit id, withdrawal id, match id, escrow id, settlement id). |
| `correlation_id` | UUID string | Ties all events/commands of one user-visible operation together; bound at the API boundary and passed to domain commands (ADR-0001:9). |
| `causation_id` | UUID string | Id of the command or upstream event that caused this event; empty only for origin commands. |
| `version` | integer | Schema version of this event type, starting at 1; bumped on breaking payload changes (§23 versioning). |
| `occurred_at` | RFC 3339 UTC timestamp | When the state change committed, not when the row was dispatched. |
| `payload` | object | Event-specific fields (see the initial list below). Amounts use exact monetary units (ARCHITECTURE.md:11). |

Aggregate stream position (used for per-aggregate ordering) is stored on the outbox row
alongside the envelope; it is transport metadata, not part of the published envelope.

Example:

```json
{
  "id": "0192f3c4-7a1e-7b02-9c11-2f6a0d5e8b77",
  "type": "deposit.completed",
  "aggregate_id": "dep_01J...",
  "correlation_id": "0192f3a1-1111-7000-8000-0000000000aa",
  "causation_id": "0192f3a2-2222-7000-8000-0000000000bb",
  "version": 1,
  "occurred_at": "2026-12-07T10:15:00Z",
  "payload": {
    "deposit_id": "dep_01J...",
    "payment_reference": "AP-2026-000123",
    "amount": "1500.00",
    "currency": "THB",
    "settlement_id": "stl_01J..."
  }
}
```

## Naming convention

- Pattern: `<aggregate>.<past-tense-action>` — lowercase ASCII, single dot separator, no
  version in the type name (the `version` field carries schema version).
- Aggregates in this catalog: `deposit`, `withdrawal`, `matching`, `escrow`, `settlement`.
- Action names describe the committed transition (e.g. `escrow.released` for
  ALLOCATED/SETTLED → RELEASED), not the request that asked for it.
- Published type names are immutable: a breaking change bumps `version`; a semantic change
  that cannot be expressed as a version bump gets a new type name instead of a rename.
- Consumers must ignore unknown additive payload fields.
- New domains (trading §15, commission §18, pool §19, …) add their own aggregate prefix under
  the same pattern; they are not in this initial list.

## Delivery guarantees

1. **Outbox after commit.** Every event row is written in the same database transaction as the
   state change and the ledger/projection/settlement writes (ADR-0001:11; ARCHITECTURE.md:11;
   MASTER-PROMPT §22). No event exists for a state change that rolled back, and no committed
   state change is missing its event.
2. **Dispatch by database polling, no broker.** A worker polls the outbox table and publishes
   committed rows (owner decision 2026-12-06; retains ADR-0001's publish-after-commit rule,
   superseding its Redis/JetStream clauses and MASTER-PROMPT §23's JetStream subscriptions —
   supersession recorded in ADR-0002, Status: Accepted). Delivery is **at-least-once**: rows are marked delivered only
   after handoff, and redelivery after crash/restart is expected.
3. **Consumer dedup before ack.** A consumer persists the event `id` (deduplication record)
   before acknowledging; a redelivered id is a no-op (ADR-0001:11). Exactly-once *effects*
   come from this dedup, not from the transport.
4. **Per-aggregate ordering, no global ordering.** Events for one aggregate are published in
   aggregate stream order; consumers that need order key on `aggregate_id` and apply events in
   `version`/stream-position order. Cross-aggregate order is undefined.
5. **Retry, dead-letter, replay, backpressure** (MASTER-PROMPT §23): failed deliveries retry
   with backoff, then move to a dead-letter set that operators can inspect and replay; the
   dispatcher applies backpressure when consumers lag (consumer lag is monitored per §36).
6. **Versioning** (§23): the `version` field changes only on breaking payload changes;
   consumers pin to a supported version range and tolerate additive fields.
7. **SSE resume and dedup** (§29): authenticated subscribers resume from their last received
   event id, skip ids they already applied, and invalidate cached reads for wallet, payments,
   matching, P2P, escrow, commission, disputes, settlement and reconciliation on each event.
8. **Database is the source of truth** (§23 "Keep financial state in the database"): events
   are notifications, never the balance record. A Redis/JetStream-style outage class cannot
   lose committed work because the outbox and all state live in the database (ADR-0001:11 —
   recovery principle retained; with polling there is no external broker to recover).
9. **Explicit acknowledgments** (§23): consumers ack only after durable processing (dedup
   record + their own writes) commits.

## Initial event list (derived from STATE-MACHINES.md)

Status column: **D01** = emitted only by a BLOCKED-PENDING-D01 transition; enablement waits on
DECISIONS-REQUIRED D01. All events use envelope version 1 at introduction.

### Deposits (aggregate `deposit`, source §10 / STATE-MACHINES §1)

| Event type | Emitted on transition | Key payload fields | Status |
| --- | --- | --- | --- |
| `deposit.created` | D-01 ∅ → CREATED | `deposit_id`, `payment_reference`, `amount`, `currency`, `actor_id` | OK |
| `deposit.instructions_issued` | D-02 CREATED → PENDING_PAYMENT | `deposit_id`, `payment_reference`, `instructions` | D01 |
| `deposit.payment_evidence_received` | D-03 PENDING_PAYMENT → VERIFYING (slip) | `deposit_id`, `evidence_id`, `uploaded_by` | OK |
| `deposit.callback_recorded` | D-04 PENDING_PAYMENT → VERIFYING (callback) | `deposit_id`, `provider_reference`, `raw_status` | D01 |
| `deposit.partially_confirmed` | D-05 VERIFYING → PARTIALLY_CONFIRMED | `deposit_id`, `confirmed_amount`, `provider_reference` | D01 |
| `deposit.confirmed` | D-06, D-07 → CONFIRMED | `deposit_id`, `confirmed_amount`, `provider_reference` | D01 |
| `deposit.hold_placed` | D-08 → ON_HOLD | `deposit_id`, `reason`, `placed_by` | OK |
| `deposit.hold_released` | D-09 ON_HOLD → VERIFYING | `deposit_id`, `reason`, `released_by`, `maker_checker` | D01 |
| `deposit.completed` | D-10 CONFIRMED → COMPLETED (settlement) | `deposit_id`, `amount`, `currency`, `settlement_id` | D01 |
| `deposit.expired` | D-11 PENDING_PAYMENT → EXPIRED | `deposit_id`, `expired_at` | OK |
| `deposit.cancelled` | D-12 → CANCELLED | `deposit_id`, `reason`, `cancelled_by` | OK (provider-linked cancel: D01) |
| `deposit.failed` | D-13 → FAILED | `deposit_id`, `failure_code`, `reason` | D01 |

### Withdrawals (aggregate `withdrawal`, source §11 / STATE-MACHINES §2)

| Event type | Emitted on transition | Key payload fields | Status |
| --- | --- | --- | --- |
| `withdrawal.requested` | W-01 ∅ → REQUESTED | `withdrawal_id`, `amount`, `currency`, `actor_id` | OK |
| `withdrawal.reserved` | W-02 REQUESTED → RESERVED | `withdrawal_id`, `reserved_amount` | OK |
| `withdrawal.routed_to_review` | W-03, W-10, W-11 → REVIEW | `withdrawal_id`, `reason`, `routed_by` | OK |
| `withdrawal.screening_started` | W-04 RESERVED → SCREENING | `withdrawal_id` | OK |
| `withdrawal.screening_cleared` | W-05 SCREENING → cleared | `withdrawal_id` | OK |
| `withdrawal.submitted` | W-05 → SUBMITTED | `withdrawal_id`, `provider_reference` | D01 |
| `withdrawal.provider_status_received` | W-06 SUBMITTED → VERIFYING | `withdrawal_id`, `provider_reference`, `raw_status` | D01 |
| `withdrawal.partially_settled` | W-07 → PARTIALLY_SETTLED (settlement) | `withdrawal_id`, `settled_amount`, `settlement_id` | D01 |
| `withdrawal.settled` | W-08, W-13 → SETTLED (settlement) | `withdrawal_id`, `settled_amount`, `settlement_id` | D01 |
| `withdrawal.timed_out` | W-09 → TIMEOUT | `withdrawal_id`, `timeout_at` | D01 |
| `withdrawal.cancelled` | W-12 → CANCELLED | `withdrawal_id`, `reason`, `cancelled_by` | OK (post-submit cancel: D01) |
| `withdrawal.reconciled` | W-13 reconciliation | `withdrawal_id`, `reconciliation_run_id`, `outcome` | D01 |

### Matching (aggregate `matching`, source §12 / STATE-MACHINES §3)

| Event type | Emitted on transition | Key payload fields | Status |
| --- | --- | --- | --- |
| `matching.opened` | M-01 ∅ → UNMATCHED | `match_id`, `request_ids[]`, `parties[]` | OK (provider references: D01) |
| `matching.partially_matched` | M-02 → PARTIALLY_MATCHED | `match_id`, `allocated_legs[]`, `remaining_amount` | OK |
| `matching.matched` | M-03 → MATCHED | `match_id`, `allocated_legs[]` | OK |
| `matching.expired` | M-04 → EXPIRED | `match_id`, `expired_at` | OK |
| `matching.cancelled` | M-05 → CANCELLED | `match_id`, `reason`, `cancelled_by` | OK |
| `matching.reconciled` | M-06 reconciliation correction | `match_id`, `reconciliation_run_id`, `outcome` | D01 (provider-dependent corrections) |
| `matching.exception_recorded` | M-06 discrepancy | `match_id`, `reconciliation_run_id`, `exception_code` | D01 (provider-dependent discrepancies) |

### Escrow (aggregate `escrow`, source §14 + §13 rules / STATE-MACHINES §4)

| Event type | Emitted on transition | Key payload fields | Status |
| --- | --- | --- | --- |
| `escrow.reserved` | E-01 ∅ → RESERVED | `escrow_id`, `offer_or_order_id`, `amount`, `currency` | OK |
| `escrow.allocated` | E-02 RESERVED → ALLOCATED | `escrow_id`, `order_id` | OK |
| `escrow.payment_marked` | E-03 mark-paid (no state change; cannot release) | `escrow_id`, `marked_by`, `evidence_id` | OK |
| `escrow.settled` | E-04 ALLOCATED → SETTLED | `escrow_id`, `conditions_met_at` | OK |
| `escrow.released` | E-05 → RELEASED (settlement) | `escrow_id`, `amount`, `settlement_id` | OK |
| `escrow.refunded` | E-06 → REFUNDED (settlement) | `escrow_id`, `amount`, `settlement_id`, `reason` | OK |
| `escrow.frozen` | E-07 → FROZEN | `escrow_id`, `reason`, `frozen_by` | OK |
| `escrow.unfrozen` | E-08 FROZEN → prior | `escrow_id`, `reason`, `unfrozen_by`, `maker_checker` | OK |
| `escrow.disputed` | E-09 → DISPUTED | `escrow_id`, `dispute_id`, `opened_by` | OK |
| `escrow.dispute_resolved` | E-10 DISPUTED → outcome | `escrow_id`, `dispute_id`, `outcome`, `resolved_by`, `maker_checker` | OK (money outcome posts via settlement) |
| `escrow.reconciled` | E-11 reconciliation | `escrow_id`, `reconciliation_run_id`, `outcome` | OK |

### Settlement (aggregate `settlement`, source §22 / STATE-MACHINES §5)

| Event type | Emitted on transition | Key payload fields | Status |
| --- | --- | --- | --- |
| `settlement.posted` | S-02 RECEIVED → POSTED | `settlement_id`, `command_type`, `aggregate_id`, `idempotency_key`, `posted_at` | OK |
| `settlement.rejected` | S-03 RECEIVED → REJECTED | `settlement_id`, `command_type`, `rejection_code`, `reason` | OK |

Notes:

- A duplicate settlement command (S-04) emits **no** event — the original outcome stands
  (idempotency, ADR-0001:11).
- Domain events such as `deposit.completed` are written to the outbox by the same settlement
  transaction that posts the ledger (S-02); `settlement.posted` is the platform-level audit
  event for that transaction.
- Total initial catalog: 44 event types (12 deposit, 12 withdrawal, 7 matching, 11 escrow,
  2 settlement).
