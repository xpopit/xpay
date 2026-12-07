---
name: payment-invariants
description: >-
  Payment security invariants checklist for this repository: idempotency,
  duplicate and replay protection, atomic settlement posting, amount/currency
  validation, isolation, audit immutability, redaction, reconciliation, and
  the untrusted-evidence rule for SMS/Android/OCR. Use when touching any
  money-moving code, docs, or tests.
---

# Payment invariants

The canonical written form is
[docs/PAYMENT-INVARIANTS.md](../../../docs/PAYMENT-INVARIANTS.md) — this skill
is the condensed checklist of the same invariants. When the two disagree, fix
this skill to match the document.

Governing sources that exist today:

- [docs/MASTER-PROMPT-XPAY-PLATFORM.md](../../../docs/MASTER-PROMPT-XPAY-PLATFORM.md)
  — sections 8 (ledger), 9–14 (AutoPeer, deposits, withdrawals, matching, P2P,
  escrow), 22 (settlement), 23 (events), 24 (database), 30 (security),
  32–33 (tests). Its SurrealDB/Redis/JetStream/NATS stack clauses (§2, §16,
  §22, §23, §33, §37) are superseded by the 2026-12-06 owner decision recorded
  in `.planning/DECISIONS-REQUIRED.md`: SQLite + PostgreSQL only — read those
  sections for settlement/event/security semantics, not for stack choice.
- `xpay-platform/docs/adr/0001-rust-runtime-and-settlement-boundary.md` —
  settlement-only posting and Phase 02 entry evidence (its SurrealDB/Redis/
  JetStream storage clauses are superseded by the 2026-12-06 owner decision
  recorded in `.planning/DECISIONS-REQUIRED.md`: SQLite + PostgreSQL only).
- `xpay-platform/docs/ARCHITECTURE.md` — transaction boundary and delivery
  constraints.
- `.memory/INVARIANTS.md` — owner hard constraints on memory handling
  (INV-01 secrets, INV-04 no fabricated results, INV-05 verbatim evidence).
- `docs/security.md` — legacy security and trust boundaries.

Check every applicable item before claiming a payment change is done. Items
whose feature does not exist yet are reported as not verified — never as
passed.

## Trust rule (read first)

**SMS, Android notifications, and OCR slips are untrusted evidence.**

- Never confirm a payment solely because a matching amount appears in an OCR
  slip or a notification.
- Parsing, OCR, and notification ingestion are input channels only; they may
  raise a pending or review state, never a posted ledger entry by themselves.
- A payment confirmation requires independently verified evidence (provider
  callback or API status from an authenticated source) or an explicitly
  authorized manual reconciliation with an audit record.

## Checklist (invariant → gate that will prove it)

- [ ] **1. Idempotency** — every financial command carries an idempotency
      key; replay returns the first result and never posts twice. Persist the
      key before accepting the command. → G10 Payment Idempotency, G03/G20.
- [ ] **2. Duplicate notification/slip detection** — payment references are
      unique; duplicate notifications, slips, or callbacks collapse to one
      effect. → G11 Duplicate and Replay Protection, G16 Payment Matching.
- [ ] **3. Replay protection** — callbacks and events are authenticated and
      deduplicated before acknowledgment; a replayed message changes nothing.
      → G11, G18 Webhook Delivery and Retry.
- [ ] **4. Transaction uniqueness** — one settlement per command; references
      and ownership enforced by unique constraints at the database. → G05
      Database Migration Tests, G10, G11.
- [ ] **5. Atomic state transitions** — a state change and its financial
      effects commit together or not at all; only settlement posts ledger
      entries, and it posts ledger, projection, settlement record, and outbox
      in one transaction; reversals append compensating entries. → G12 Payment
      State Machine, G04 Domain Logic Tests, G08 Integration Tests.
- [ ] **6. Amount and currency validation** — exact monetary units; verify
      amount, currency, and final status from an authenticated source before
      posting; never derive them from an untrusted copy. → G04, G15 OCR Slip
      Processing (mismatch fixtures), G16.
- [ ] **7. Merchant/actor isolation** — object-level authorization on every
      read and write; no cross-merchant access (IDOR is a review failure);
      operator mutations require maker-checker. → G09 Authentication and
      Authorization.
- [ ] **8. Webhook auth and retry safety** — authenticate callbacks, validate
      payloads, make retries safe through idempotency; uncertain provider
      status keeps funds on hold rather than guessing. → G18.
- [ ] **9. Immutable audit evidence** — the ledger is append-only with
      compensating reversals, never edits; audit records cannot be rewritten.
      → G09, G21 Final Verification (evidence completeness).
- [ ] **10. Sensitive-data redaction** — never persist credentials, API keys,
      tokens, bank secrets, or unredacted customer payment data in code, docs,
      logs, or knowledge bases. (.memory/INVARIANTS.md INV-01.) → G20
      Regression Tests (full-gate redaction step), G09.
- [ ] **11. Reconciliation consistency** — trial balance, authorized-supply
      reconciliation, rebuildable AVAILABLE/RESERVED/LOCKED/PENDING
      projections; committed settlements reconstructable from the database
      even if the event transport is down. → G17 Reconciliation, G20.

Ledger-level rules that ride along: no negative balance; funded issuance and
explicit supply changes (MASTER-PROMPT §6, §8).

## Real-money and production gate

- **Real money stays disabled** until the security and reconciliation gates
  hold PASS verdicts with recorded evidence — G09, G10, G11, G12, G17, G18 in
  [docs/QA-PLAN.md](../../../docs/QA-PLAN.md) — and the owner approves
  enablement (decision D06 in
  `xpay-platform/docs/DECISIONS-REQUIRED.md`). Real money is disabled by
  default (MASTER-PROMPT §37); no production payment system access without
  explicit authorization; sandbox-first (decision D01 for provider semantics).
- Until then: synthetic and sandbox flows only; no ledger posting based on
  untrusted evidence alone.

## How to use this checklist

1. Before implementing: mark which items your change affects.
2. After implementing: for each affected item, show the test or check that
   proves it, or report it as not verified — never as passed without
   execution.
3. Payment gates G09–G18 in [docs/QA-PLAN.md](../../../docs/QA-PLAN.md) are
   where runtime proof lands; until their owning phases exist, the honest
   status is "command TBD in the owning phase" / "not yet run in this cycle".
