# XPay state machines — deposits, withdrawals, matching, escrow, settlement

Phase 01 contract-planning draft. Every state and transition below is derived from the
cited source sections; where the source gives no canonical state identifiers, the
identifiers are marked **proposed** and must be pinned in the API contract before
implementation.

## Sources

- [MASTER-PROMPT §10–§14](../../docs/MASTER-PROMPT-XPAY-PLATFORM.md) — deposits (§10, canonical
  state list), withdrawals (§11), matching (§12), P2P (§13, escrow interaction only), escrow (§14).
- [MASTER-PROMPT §22](../../docs/MASTER-PROMPT-XPAY-PLATFORM.md) — settlement as the sole posting
  boundary (the settlement machine is defined here because §10–§14 do not contain it).
- [MASTER-PROMPT §8](../../docs/MASTER-PROMPT-XPAY-PLATFORM.md) — ledger idempotency, compensating
  reversals, projections; [§9](../../docs/MASTER-PROMPT-XPAY-PLATFORM.md) — AutoPeer verification
  rules; [§25](../../docs/MASTER-PROMPT-XPAY-PLATFORM.md) — API idempotency and deposit
  instructions; [§27](../../docs/MASTER-PROMPT-XPAY-PLATFORM.md) — maker-checker and admin
  sensitive operations; [§30](../../docs/MASTER-PROMPT-XPAY-PLATFORM.md) — RBAC, object-level
  access, callback validation, fraud monitoring.
- [ADR-0001](adr/0001-rust-runtime-and-settlement-boundary.md) — only settlement posts ledger
  entries; the settlement transaction contains idempotency, projections, settlement record and
  outbox; publish after commit; consumers persist deduplication before acknowledging
  (`adr/0001-rust-runtime-and-settlement-boundary.md:11`); correlation bound at the API boundary
  (`adr/0001-rust-runtime-and-settlement-boundary.md:9`).
- [DECISIONS-REQUIRED.md](DECISIONS-REQUIRED.md) — **D01**: confirm AutoPeer manual versions,
  sandbox access and final payment verification rules; blocks AutoPeer implementation and
  provider E2E.
- [GAP-ANALYSIS.md](GAP-ANALYSIS.md) — AutoPeer manual review: open questions on final provider
  statuses/amounts, callback authenticity and replay prevention, and explicit mapping of
  cancellation/timeout states "before any hold can be released".
- [ARCHITECTURE.md](ARCHITECTURE.md) — REST financial commands carry an explicit idempotency key
  (`ARCHITECTURE.md:7`); settlement writes ledger entries, projections, settlement record and
  outbox atomically (`ARCHITECTURE.md:11`).

**Storage/delivery supersession (owner decision 2026-12-06, binding):** SurrealDB, Redis,
NATS/JetStream, Kafka and Kubernetes are cut. Storage is SQLite (local-demo default) with
PostgreSQL compatibility; outbox delivery is database polling (no broker). The settlement
boundary, outbox-after-commit and idempotency principles of ADR-0001 stand; its
SurrealDB/Redis/JetStream clauses are superseded by
[ADR-0002](adr/0002-storage-backend-sqlite-and-postgresql.md) (Status: Accepted), which
quotes them clause by clause. MASTER-PROMPT §23's "Durable JetStream subscriptions" is
superseded by the same owner decision (ADR-0002 records it: there is no broker to subscribe
to). Where a row below depends on those clauses, it is noted, not guessed.

## How to read these tables

### Roles

| Role | Meaning | Source |
| --- | --- | --- |
| customer | Authenticated end user acting on their own records | MASTER-PROMPT §26, §30 (object-level access) |
| finance | Operator for payment operations | GAP-ANALYSIS (auth row: "customer/finance roles and maker-checker"), §34 |
| admin | Platform administrator; sensitive operations need permission, reason, confirmation, maker-checker and audit | MASTER-PROMPT §27 |
| system | API/worker processes executing internal commands and timers | ADR-0001 (Axum API + Tokio worker) |
| settlement | The sole financial posting boundary | ADR-0001; MASTER-PROMPT §22 |
| provider callback | Inbound AutoPeer callback; authenticated by callback validation, authenticity unverified | MASTER-PROMPT §9, §30; GAP-ANALYSIS (open questions) |

### Idempotency key rules

| Rule | Definition | Source |
| --- | --- | --- |
| R1 | Client-supplied `Idempotency-Key` on REST financial commands, unique per (actor, command type); replay returns the original response without re-executing | ARCHITECTURE.md:7; MASTER-PROMPT §25 |
| R2 | Idempotency record persisted in the same database transaction as ledger, projections, settlement record and outbox | ADR-0001:11; ARCHITECTURE.md:11 |
| R3 | Provider callbacks deduplicated on provider callback/transaction id; replay protection is unverified | GAP-ANALYSIS (AutoPeer open questions); MASTER-PROMPT §9 |
| R4 | Timer/expiry commands use a deterministic key: aggregate id + scheduled instant; re-fired timers no-op | Convention introduced here for backend-owned deadlines (MASTER-PROMPT §13 backend deadline, §12 expiry) |
| R5 | Reconciliation commands use: reconciliation run id + provider/external reference | MASTER-PROMPT §11–§12, §22 (reconciliation) |

### Ledger rule

Per ADR-0001 (`adr/0001-rust-runtime-and-settlement-boundary.md:11`), **only settlement posts
financial ledger entries**. All other transitions answer **No** in the "Posts ledger?" column.
A transition that moves money either (a) is executed inside the settlement transaction and
answers **Yes — settlement only**, or (b) issues a settlement command and answers **No — issues
settlement command**. Reservations and freezes update wallet projections and domain records
only; whether RESERVED/LOCKED projections are rebuilt from the ledger alone or from ledger plus
domain records is an open item (see [Open items](#open-items)).

### Status column

- **OK** — transition is derivable from the cited sections without guessing provider behavior.
- **BLOCKED-PENDING-D01** — the transition depends on AutoPeer sandbox/provider semantics that
  D01 has not approved (manual versions, sandbox access, final payment verification rules,
  callback authenticity, status/cancellation/timeout mapping). Implement the state machine
  shape, but do not enable the transition until D01 closes.

### Acceptance test column

Every transition row names its acceptance test: `sm_<transition>` with the transition id
lowercased and its dash replaced by an underscore (D-01 → `sm_d_01`, W-08 → `sm_w_08`,
S-02 → `sm_s_02`). These are **normative test case names**: Phase 02+ implements them as
automated tests under exactly these names, the same convention
[DATABASE-ACCEPTANCE.md](DATABASE-ACCEPTANCE.md) uses for its `db_*` cases. As of this
draft no Rust workspace exists under `xpay-platform/`, so every `sm_*` case is an
obligation with status **not yet run**, exactly like the `db_*` cases.

Each `sm_*` case asserts, for its own row: the trigger/command executes only for the
authorized role with the row's permission check; the transition fires from the listed
source state(s) and is rejected from any other state; the emitted event matches the row;
the posting policy matches the "Posts ledger?" column; and the row's idempotency key rule
holds on replay. Gate mapping (QA-PLAN G01–G21 — use gate *names* if numbering is
ambiguous):

- transition legality and illegal-transition rejection → **G12 Payment State Machine**
- role/permission failures per row → **G09 Authentication and Authorization**
- rows with idempotency rules R1/R2 → **G10 Payment Idempotency**
- rows with idempotency rule R3 (callback dedup) → **G11 Duplicate and Replay Protection**
- matching rows M-02/M-03 (concurrent over-allocation) → **G16 Payment Matching**, plus
  `db_concurrent_allocation_two_writers_one_balance`
- rows whose "Posts ledger?" answers **Yes** → additionally covered by the `db_*` cases in
  [DATABASE-ACCEPTANCE.md](DATABASE-ACCEPTANCE.md) (AC-DB-01…AC-DB-04, both engines) for
  atomic posting, duplicate replay and outbox recovery
- settlement delivery rows S-05/S-06 → `db_outbox_recovery_after_crash_delivers_once`,
  `db_outbox_poll_two_workers_no_double_delivery`

An `sm_*` case whose row is BLOCKED-PENDING-D01 is written and reviewed with the machine
shape but stays disabled until D01 closes, mirroring the row's Status.

---

## 1. Deposits — MASTER-PROMPT §10

Source: §10 "Track CREATED, PENDING_PAYMENT, VERIFYING, PARTIALLY_CONFIRMED, CONFIRMED,
COMPLETED, FAILED, EXPIRED, CANCELLED and ON_HOLD. Validate unique payment references and post
only verified payments."

### States (canonical — §10)

| State | Meaning |
| --- | --- |
| CREATED | Deposit intent recorded with a unique payment reference |
| PENDING_PAYMENT | Awaiting customer payment / evidence |
| VERIFYING | Payment evidence received, verification in progress |
| PARTIALLY_CONFIRMED | Provider evidence confirms part of the amount (§9 partial settlement) |
| CONFIRMED | Verified: amount, currency, authenticity and final status checked (§9) |
| COMPLETED | Verified payment posted by settlement (§10 "post only verified payments") |
| FAILED | Verification failed or provider failure |
| EXPIRED | Payment window elapsed |
| CANCELLED | Cancelled before/without a verified payment |
| ON_HOLD | Held by risk or while provider status is uncertain |

### Transitions

| # | From → To | Trigger / command | Authorized role | Permission check | Idempotency key rule | Emitted event | Posts ledger? | Status | Acceptance test |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| D-01 | ∅ → CREATED | `deposit.create` (REST) | customer | Authenticated; object-level: account/wallet owned by actor (§30); unique payment reference enforced (§10) | R1 | `deposit.created` | No | OK | sm_d_01 |
| D-02 | CREATED → PENDING_PAYMENT | `deposit.issue_instructions` — return authorized deposit instructions or explicit unsupported-asset error (§25) | customer (self-service) | Object-level; instructions only from an authorized integration (GAP-ANALYSIS: deposit instructions require an authorized integration) | R1 | `deposit.instructions_issued` | No | BLOCKED-PENDING-D01 — payment-reference semantics come from AutoPeer (GAP-ANALYSIS; D01) | sm_d_02 |
| D-03 | PENDING_PAYMENT → VERIFYING | `deposit.upload_slip` — customer slip upload (GAP-ANALYSIS: customer manual documents slip upload) | customer | Object-level; file format checks only — content authenticity is D01 territory | R1 | `deposit.payment_evidence_received` | No | OK (downstream verification is D01-gated) | sm_d_03 |
| D-04 | PENDING_PAYMENT → VERIFYING | Inbound provider callback (§9 callbacks) | provider callback | Callback validation (§30); authenticity and replay protection unverified (GAP-ANALYSIS) | R3 | `deposit.callback_recorded` | No | BLOCKED-PENDING-D01 | sm_d_04 |
| D-05 | VERIFYING → PARTIALLY_CONFIRMED | Provider status/amount shows partial confirmation (§9, §10) | system | Internal; only after approved status mapping — §9 requires verifying authenticity, amount, currency and final status before posting | R3 / R5 | `deposit.partially_confirmed` | No | BLOCKED-PENDING-D01 | sm_d_05 |
| D-06 | VERIFYING → CONFIRMED | Full confirmation from verified provider evidence (§9, §10) | system | Same as D-05 | R3 / R5 | `deposit.confirmed` | No | BLOCKED-PENDING-D01 | sm_d_06 |
| D-07 | PARTIALLY_CONFIRMED → CONFIRMED | Remaining amount confirmed | system | Same as D-05 | R3 / R5 | `deposit.confirmed` | No | BLOCKED-PENDING-D01 | sm_d_07 |
| D-08 | CREATED, PENDING_PAYMENT, VERIFYING, PARTIALLY_CONFIRMED → ON_HOLD | Risk hold (§30 fraud monitoring) or uncertain provider status (§11 hold principle applied to §10 ON_HOLD) | admin (risk) / system | Admin: permission + reason + audit (§27). System: risk rules | R1 (admin) / R4 (system) | `deposit.hold_placed` | No | OK | sm_d_08 |
| D-09 | ON_HOLD → VERIFYING | `deposit.release_hold` | admin | Maker-checker + reason + confirmation + audit (§27); GAP-ANALYSIS requires explicit provider status mapping "before any hold can be released" | R1 | `deposit.hold_released` | No | BLOCKED-PENDING-D01 | sm_d_09 |
| D-10 | CONFIRMED → COMPLETED | `settlement.post` for the verified payment (§10 "post only verified payments", §22) | settlement | Internal boundary: validates command, idempotency, transition and funds (§22); no user-facing permission | R2 | `deposit.completed` | **Yes — settlement only** (ADR-0001) | BLOCKED-PENDING-D01 — final payment verification rules are D01's approval target | sm_d_10 |
| D-11 | PENDING_PAYMENT → EXPIRED | Payment window elapsed (backend timer) | system | Internal expiry policy | R4 | `deposit.expired` | No | OK | sm_d_11 |
| D-12 | CREATED, PENDING_PAYMENT → CANCELLED | `deposit.cancel` (customer, unpaid) or admin cancel | customer / admin | Object-level / maker-checker + reason + audit (§27) | R1 | `deposit.cancelled` | No | OK for unpaid internal cancel; any cancel that must also cancel provider-side state is BLOCKED-PENDING-D01 (GAP-ANALYSIS cancellation mapping) | sm_d_12 |
| D-13 | VERIFYING, PARTIALLY_CONFIRMED → FAILED | Verification failed — amount, currency, authenticity or status mismatch (§9) | system | Approved verification rules (D01) | R3 / R5 | `deposit.failed` | No — any posted amount is corrected only by a settlement compensating reversal (§8) | BLOCKED-PENDING-D01 | sm_d_13 |

Terminal states: COMPLETED, FAILED, EXPIRED, CANCELLED. ON_HOLD exits only via D-09 or a
D-08-style cancel (admin, maker-checker).

---

## 2. Withdrawals — MASTER-PROMPT §11

Source: §11 "Verify eligibility, reserve, screen, submit, verify and settle. Handle partial
settlement, timeout, review, cancellation and reconciliation. Keep holds while provider status
is uncertain."

§11 gives workflow verbs, **not canonical state identifiers**. The identifiers below are
**proposed**, mapped 1:1 to §11's own words, and must be pinned in the API contract.

### States (proposed — derived from §11 verbs)

| State | Meaning | Source word |
| --- | --- | --- |
| REQUESTED | Withdrawal request recorded | workflow start implied by §11 |
| RESERVED | Eligibility passed, funds reserved | §11 "reserve" |
| SCREENING | AML/screening in progress (§30 KYC/AML) | §11 "screen" |
| SUBMITTED | Sent to provider | §11 "submit" |
| VERIFYING | Provider acknowledged; status uncertain — holds stay while uncertain | §11 "verify", "keep holds while provider status is uncertain" |
| PARTIALLY_SETTLED | Provider settled part of the amount | §11 "partial settlement" |
| SETTLED | Fully settled | §11 "settle" |
| TIMEOUT | Provider timeout elapsed | §11 "timeout" |
| REVIEW | Routed to operator review | §11 "review" |
| CANCELLED | Cancelled | §11 "cancellation" |

Reconciliation (§11) is an operation that can move TIMEOUT/VERIFYING/REVIEW states; it is
modeled as transitions, not a state.

### Transitions

| # | From → To | Trigger / command | Authorized role | Permission check | Idempotency key rule | Emitted event | Posts ledger? | Status | Acceptance test |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| W-01 | ∅ → REQUESTED | `withdrawal.create` (REST) | customer | Authenticated; object-level; KYC/risk status permits withdrawal (§7, §11 eligibility) | R1 | `withdrawal.requested` | No | OK | sm_w_01 |
| W-02 | REQUESTED → RESERVED | `withdrawal.verify_eligibility` + `reserve` (§11) | system | Eligibility rules; available balance sufficient; reservation recorded against the wallet | R1 | `withdrawal.reserved` | No — wallet projections only; ledger posting is settlement-exclusive (ADR-0001) | OK | sm_w_02 |
| W-03 | REQUESTED → REVIEW | Eligibility fails (risk/KYC) | system | Internal risk rules | R4 | `withdrawal.routed_to_review` | No | OK | sm_w_03 |
| W-04 | RESERVED → SCREENING | `withdrawal.screen` (§11, §30) | system | Internal screening rules; failure routes to REVIEW | R1 | `withdrawal.screening_started` | No | OK | sm_w_04 |
| W-05 | SCREENING → SUBMITTED | `withdrawal.screening_cleared` then `withdrawal.submit` — send to provider (§11) | system (worker); operator-initiated: finance | System: internal policy. Manual submit: finance role + maker-checker (§27) | R1; provider-side dedup unverified | `withdrawal.screening_cleared`, `withdrawal.submitted` | No | BLOCKED-PENDING-D01 (provider submission and sandbox semantics; D01) | sm_w_05 |
| W-06 | SUBMITTED → VERIFYING | Provider acknowledgment / status callback or query (§11 "verify") | system / provider callback | Callback validation (§30); authenticity unverified (GAP-ANALYSIS); hold reservations while status uncertain (§11) | R3 | `withdrawal.provider_status_received` | No | BLOCKED-PENDING-D01 | sm_w_06 |
| W-07 | VERIFYING → PARTIALLY_SETTLED | Provider confirms partial payout (§11) | system → settlement | Approved final-status mapping (§9: verify authenticity, amount, currency, final status before posting) | R2 | `withdrawal.partially_settled` | **Yes — settlement only** | BLOCKED-PENDING-D01 | sm_w_07 |
| W-08 | VERIFYING, PARTIALLY_SETTLED → SETTLED | Final verified provider status + settlement post (§11, §22) | system → settlement | §22 validation of command, idempotency, transition, funds | R2 | `withdrawal.settled` | **Yes — settlement only** | BLOCKED-PENDING-D01 | sm_w_08 |
| W-09 | SUBMITTED, VERIFYING → TIMEOUT | Provider timeout elapsed (§11) | system | Deterministic timer | R4 | `withdrawal.timed_out` | No | BLOCKED-PENDING-D01 — GAP-ANALYSIS: timeout states require explicit mapping before any hold can be released | sm_w_09 |
| W-10 | TIMEOUT → REVIEW | Automatic routing after timeout (§11) | system | Internal | R4 (withdrawal id + timeout instant) | `withdrawal.routed_to_review` | No | OK (routing only; resolution is D01-gated) | sm_w_10 |
| W-11 | any active → REVIEW | `withdrawal.route_to_review` (risk/operator) | admin / finance | Permission + reason + audit (§27) | R1 | `withdrawal.routed_to_review` | No | OK | sm_w_11 |
| W-12 | REQUESTED, RESERVED, SCREENING, REVIEW → CANCELLED | `withdrawal.cancel` (§11) | customer (own, pre-submit) / finance (post-reserve) | Object-level / maker-checker + reason + audit (§27) | R1 | `withdrawal.cancelled` | No — reservation released via projection; posted amounts corrected only by settlement compensating entries (§8) | OK before provider submit; cancellation after submit is BLOCKED-PENDING-D01 (cancellation mapping, GAP-ANALYSIS) | sm_w_12 |
| W-13 | VERIFYING, TIMEOUT, REVIEW → SETTLED | `reconciliation.match` (§11 reconciliation) | system (reconciliation worker) | Must locate verified provider evidence (§9) before settlement | R5 | `withdrawal.reconciled` (+ `withdrawal.settled` if posting) | Yes — only through a settlement command | BLOCKED-PENDING-D01 | sm_w_13 |

Invariant: while provider status is uncertain the withdrawal stays in VERIFYING — reservations
hold, nothing releases (§11).

---

## 3. Matching — MASTER-PROMPT §12

Source: §12 "Full and partial matching, one-to-many and many-to-one, expiry, cancellation and
reconciliation. Prevent concurrent over-allocation and retain verified parties and references."

§12 does not name the matched object and gives no canonical state identifiers; identifiers
below are **proposed** from §12's own words.

### States (proposed — derived from §12)

| State | Meaning | Source word |
| --- | --- | --- |
| UNMATCHED | Open request awaiting allocation | implied by matching workflow |
| PARTIALLY_MATCHED | Some legs allocated (partial, one-to-many, many-to-one) | §12 "partial matching", "one-to-many and many-to-one" |
| MATCHED | Fully allocated | §12 "full ... matching" |
| EXPIRED | Match window elapsed | §12 "expiry" |
| CANCELLED | Cancelled before full match | §12 "cancellation" |

### Transitions

| # | From → To | Trigger / command | Authorized role | Permission check | Idempotency key rule | Emitted event | Posts ledger? | Status | Acceptance test |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| M-01 | ∅ → UNMATCHED | `matching.open` — register a matchable request carrying verified parties and references (§12) | system / finance | Entry requires already-verified parties and references (§12); provider-side reference verification is D01-gated | R1 | `matching.opened` | No | OK once upstream references are verified (D01 for provider references) | sm_m_01 |
| M-02 | UNMATCHED → PARTIALLY_MATCHED | `matching.allocate` — partial allocation, one-to-many / many-to-one (§12) | system | Concurrency control: reject concurrent over-allocation (§12; QA G12 §31; integration "competing allocations" §33) | R1 (allocation id = match id + leg ids) | `matching.partially_matched` | No | OK | sm_m_02 |
| M-03 | PARTIALLY_MATCHED → MATCHED | `matching.allocate` fills the remainder (§12 full matching) | system | Same over-allocation guard (§12) | R1 (match id + leg ids) | `matching.matched` | No | OK | sm_m_03 |
| M-04 | UNMATCHED, PARTIALLY_MATCHED → EXPIRED | Match window elapsed (backend timer, §12 expiry) | system | Internal expiry policy | R4 (match id + expiry instant) | `matching.expired` | No — allocations released via projection | OK | sm_m_04 |
| M-05 | UNMATCHED, PARTIALLY_MATCHED → CANCELLED | `matching.cancel` (§12) | customer (own request) / finance (operator override) | Object-level / maker-checker + reason + audit (§27) | R1 | `matching.cancelled` | No | OK | sm_m_05 |
| M-06 | MATCHED, EXPIRED → MATCHED / UNMATCHED / REVIEW | `matching.reconcile` — reconciliation correction (§12) | system | Internal reconciliation; discrepancies route to review | R5 | `matching.reconciled`, `matching.exception_recorded` | No — postings only via settlement | BLOCKED-PENDING-D01 when the correction relies on provider status mapping | sm_m_06 |

Invariant: allocations are guarded against concurrent over-allocation (§12); a rejected
over-allocation attempt is not a transition.

---

## 4. Escrow — MASTER-PROMPT §14 (with §13 interactions)

Source: §14 "Reserve for offers and orders, allocate, settle, release, refund, freeze and
reconcile. Prevent overselling, double mutation and settlement while disputed."
Interactions from §13: backend owns the ten-minute deadline; a mark-paid action cannot release
escrow; unverified expiry routes to review or dispute.

§14 gives no canonical state identifiers; identifiers below are **proposed** from §14's words.

### States (proposed — derived from §14)

| State | Meaning | Source word |
| --- | --- | --- |
| RESERVED | Funds reserved for an offer or order | §14 "reserve for offers and orders" |
| ALLOCATED | Reserved funds earmarked to a specific order | §14 "allocate" |
| SETTLED | Escrow conditions met, awaiting release/refund (interpretation of §14 "settle"; money moves at release/refund) | §14 "settle" |
| RELEASED | Funds released to the counterparty | §14 "release" |
| REFUNDED | Funds refunded to the payer | §14 "refund" |
| FROZEN | Frozen by risk or administration | §14 "freeze" |
| DISPUTED | Disputed — no settlement while disputed (§14) | §14 "settlement while disputed"; §13 disputes |

### Transitions

| # | From → To | Trigger / command | Authorized role | Permission check | Idempotency key rule | Emitted event | Posts ledger? | Status | Acceptance test |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| E-01 | ∅ → RESERVED | `escrow.reserve` on offer/order creation (§14; §13 offers/orders) | customer | Authenticated; object-level; available balance — prevents overselling (§14) | R1 | `escrow.reserved` | No — reservation only (ADR-0001) | OK | sm_e_01 |
| E-02 | RESERVED → ALLOCATED | `escrow.allocate` — order matched/accepted (§14) | system / customer (order acceptance, §13) | Object-level; guard against double mutation (§14) | R1 (escrow id + order id) | `escrow.allocated` | No | OK | sm_e_02 |
| E-03 | ALLOCATED → ALLOCATED | `escrow.mark_paid` — records payment evidence only; **cannot release escrow** (§13) | customer (participant) | Object-level; evidence recorded, not verified | R1 | `escrow.payment_marked` | No | OK | sm_e_03 |
| E-04 | ALLOCATED → SETTLED | `escrow.settle` — payment evidence verified under §13 rules (backend owns the ten-minute deadline) | system | Internal: verified evidence + deadline rules; mark-paid alone is insufficient (§13) | R1 | `escrow.settled` | No — funds move at release/refund via settlement | OK | sm_e_04 |
| E-05 | ALLOCATED, SETTLED → RELEASED | `escrow.release` — verified payment and conditions met; not while DISPUTED or FROZEN (§14) | settlement (executed inside the settlement transaction, §22) | §22 validation; dispute/freeze check (§14) | R2 | `escrow.released` | **Yes — settlement only** (ADR-0001) | OK | sm_e_05 |
| E-06 | RESERVED, ALLOCATED, SETTLED → REFUNDED | `escrow.refund` — order cancelled, or dispute outcome; unverified expiry routes to review/dispute instead of direct refund (§13) | settlement (posting); decision by system / finance | Manual decision: finance + maker-checker (§27); §22 validation | R2 | `escrow.refunded` | **Yes — settlement only** | OK | sm_e_06 |
| E-07 | RESERVED, ALLOCATED, SETTLED, DISPUTED → FROZEN | `escrow.freeze` (§14) | admin (risk) | Permission + reason + confirmation + audit (§27) | R1 | `escrow.frozen` | No | OK | sm_e_07 |
| E-08 | FROZEN → prior state | `escrow.unfreeze` | admin | Maker-checker + reason + audit (§27) | R1 | `escrow.unfrozen` | No | OK | sm_e_08 |
| E-09 | ALLOCATED, SETTLED → DISPUTED | `escrow.dispute_open` (§13 disputes; §14 no settlement while disputed) | customer (participant) / admin | Object-level participant / admin permission + reason | R1 | `escrow.disputed` | No | OK | sm_e_09 |
| E-10 | DISPUTED → ALLOCATED, SETTLED, RELEASED, REFUNDED | `escrow.dispute_resolve` | admin (dispute handler) | Maker-checker + reason + confirmation + audit (§27 sensitive operation) | R1 | `escrow.dispute_resolved` | Money outcomes: **Yes — settlement only**; non-money outcomes: No | OK | sm_e_10 |
| E-11 | any → any | `escrow.reconcile` (§14) | system | Internal reconciliation; mismatches route to review | R5 | `escrow.reconciled` | No — corrections only via settlement | OK | sm_e_11 |

Invariants: prevent overselling (E-01 balance check), prevent double mutation (E-02/E-04
guards), no settlement while disputed or frozen (E-05/E-06 checks).

---

## 5. Settlement — MASTER-PROMPT §22

Source: §22 "Sole authorized posting boundary. Validate command, idempotency, transition and
funds, then atomically post ledger, projection, settlement and outbox."
(§10–§14 contain no settlement states; the identifiers below are **proposed** from §22's
validation/posting sequence.) The §22 sentence "Verify guarantees of the selected SurrealDB
version and storage backend" is superseded by the owner decision of 2026-12-06: SQLite
(default) with PostgreSQL compatibility, proven by rollback, concurrency, duplicate-command
and recovery tests before financial deployment.

### States (proposed — derived from §22)

| State | Meaning |
| --- | --- |
| RECEIVED | Settlement command accepted, validation not yet complete |
| REJECTED | Validation failed (transition, funds, or idempotency conflict with a different payload) |
| POSTED | Transaction committed: ledger + projection + settlement record + outbox, atomically (§22) |

Outbox delivery after POSTED is a delivery concern, not a financial state; it is specified in
[EVENT-CATALOG.md](EVENT-CATALOG.md).

### Transitions

| # | From → To | Trigger / command | Authorized role | Permission check | Idempotency key rule | Emitted event | Posts ledger? | Status | Acceptance test |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| S-01 | ∅ → RECEIVED | Settlement command from a domain (deposit completion, withdrawal settle, escrow release/refund, …) or admin correction | domain services; admin corrections: admin | Admin corrections: permission + reason + confirmation + maker-checker + audit (§27); "Balances change through settlement" (§27) | R1 (command) | none yet | No | OK | sm_s_01 |
| S-02 | RECEIVED → POSTED | `settlement.post` — validate command, idempotency, transition and funds, then atomically post ledger, projection, settlement and outbox (§22; ARCHITECTURE.md:11) | settlement | Internal boundary — no user-facing permission (ADR-0001) | R2 — idempotency persisted in the same transaction | domain event via outbox (e.g. `deposit.completed`) + `settlement.posted` | **Yes — the only ledger poster** (ADR-0001) | OK; deployment gated on storage guarantee evidence (owner decision: SQLite/PostgreSQL tests; DECISIONS D07's SurrealDB wording is superseded and the register needs amending) | sm_s_02 |
| S-03 | RECEIVED → REJECTED | Validation failure: illegal transition, insufficient funds, or idempotency key reused with a different payload | settlement | Internal | R2 (conflict returns original outcome or rejects, never double-posts) | `settlement.rejected` | No | OK | sm_s_03 |
| S-04 | RECEIVED → POSTED (duplicate) | Replay of an already-persisted idempotency key returns the original outcome | settlement | Internal | R2 | none emitted (dedup by design) | No — original posting stands | OK | sm_s_04 |
| S-05 | POSTED → delivered | Database-polling dispatcher reads committed outbox rows and publishes after commit (owner decision 2026-12-06; ADR-0001 publish-after-commit) | system (worker) | Internal | Outbox row id; redelivery permitted — consumers dedup before ack (ADR-0001:11) | same event id redelivered | No | OK — supersedes the JetStream/Redis clauses of ADR-0001:11 and MASTER-PROMPT §23 per ADR-0002 (Accepted) | sm_s_05 |
| S-06 | POSTED → delivered (recovery) | Worker crash/restart: committed settlements reconstructable from the database; polling resumes from undelivered outbox rows | system (worker) | Internal | Outbox row id | same event id redelivered | No | OK — retains the ADR-0001 recovery principle without broker infrastructure | sm_s_06 |

---

## Out of scope

- **P2P offers/orders (MASTER-PROMPT §13)** — not in the requested domain list; only its
  escrow-relevant rules (ten-minute backend deadline, mark-paid cannot release escrow,
  unverified expiry → review/dispute) are folded into §4 above.
- Trading (§15), referral (§16), buyback (§17), commission (§18), pool (§19), games (§21) and
  dispute workflow internals — separate machines, later phases.

## Open items

1. **Proposed state identifiers** for withdrawals, matching, escrow and settlement must be
   pinned in the API contract (API-CONTRACT / openapi.yaml) before implementation; only
   deposits (§10) has a canonical list.
2. **Matching's matched object** is not named in §12 — confirm whether it pairs deposit and
   withdrawal intents, P2P orders, or something else, before wiring M-01.
3. **Projection rebuild path**: §8 requires rebuildable AVAILABLE/RESERVED/LOCKED/PENDING
   projections while ADR-0001 restricts ledger posting to settlement — confirm in
   LEDGER-INVARIANTS whether reservations rebuild from ledger alone or ledger + domain records.
4. **All BLOCKED-PENDING-D01 rows** unblock only when DECISIONS-REQUIRED D01 closes (manual
   versions, sandbox access, final payment verification rules).
5. **DECISIONS D07** still says "Pin SurrealDB version/storage backend"; the owner decision of
   2026-12-06 supersedes that wording (SQLite + PostgreSQL). The decision register should be
   amended when next touched — not done in this file.
