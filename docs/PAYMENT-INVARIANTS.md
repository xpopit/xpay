# Payment Invariants

*Written 2026-12-07. These invariants are binding for every change that touches money, payment evidence, or settlement in this repository — the legacy PayMux monolith in the root and the new Rust platform under `xpay-platform/`. The settlement boundary is defined in [MASTER-PROMPT](MASTER-PROMPT-XPAY-PLATFORM.md) §22 and [ARCHITECTURE](../xpay-platform/docs/ARCHITECTURE.md); the gates that verify these invariants are listed in [QA-PLAN](QA-PLAN.md). Note: MASTER-PROMPT's SurrealDB/Redis/JetStream/NATS stack clauses (§2, §16, §22, §23, §33, §37) are superseded by the 2026-12-06 owner decision recorded in [.planning/DECISIONS-REQUIRED.md](../.planning/DECISIONS-REQUIRED.md) — SQLite + PostgreSQL only; the settlement rules themselves still apply.*

## Trust rule (read first)

**SMS, Android notifications and OCR slips are untrusted evidence.**

- Never confirm a payment solely because a matching amount appears in an OCR slip or a notification.
- Confirmation requires independently verified evidence — provider API/callback verified for authenticity, amount, currency and final status ([MASTER-PROMPT](MASTER-PROMPT-XPAY-PLATFORM.md) §9) — or an explicitly authorized manual reconciliation recorded with actor and reason.
- Parsing, OCR and notification ingestion are input channels only; they may raise a pending or review state, never a posted ledger entry by themselves.
- **Real-money stays disabled** until the security gates and the reconciliation gate pass with recorded evidence (G09, G10, G11, G12, G17, G18 in [QA-PLAN](QA-PLAN.md)) and the owner approves real-money enablement (decision D06 in [DECISIONS-REQUIRED](../xpay-platform/docs/DECISIONS-REQUIRED.md)). Real money is disabled by default ([MASTER-PROMPT](MASTER-PROMPT-XPAY-PLATFORM.md) §37); no production payment system access without explicit authorization.

## Invariants

Each invariant states the rule, where it is anchored in this repository, and which gates verify it.

### 1. Idempotency

Every money-moving command carries an idempotency key; replaying the same key returns the first result and never posts a second time.

- Anchors: `internal/migrations/sqlite/0025_idempotency_owner.sql`, `internal/migrations/sqlite/0030_money_idempotency.sql`, `internal/httpapi/idempotency_object_test.go`; [MASTER-PROMPT](MASTER-PROMPT-XPAY-PLATFORM.md) §8 and §22 (settlement validates idempotency before posting).
- Verified by: G10 (Payment Idempotency), G03/G20 through the suite.

### 2. Duplicate notification/slip detection

The same notification, slip, payment reference or callback is ingested once. Duplicates are recorded and ignored — never posted twice.

- Anchors: unique payment references [MASTER-PROMPT](MASTER-PROMPT-XPAY-PLATFORM.md) §10; unique references enforced at the schema level §24; deduplication rules §21 and §23.
- Verified by: G11 (Duplicate and Replay Protection), G16 (Payment Matching).

### 3. Replay protection

Signed callbacks, webhooks and device events are validated (signature plus timestamp/nonce) and rejected on replay; signing secrets are stored encrypted and never logged.

- Anchors: `internal/outbound/endpoints.go` (per-endpoint signing secret — struct field and secret-management functions at lines 35, 58, 148, 166; encryption in `storeSecret` at line 176) with tests in `internal/outbound/endpoints_test.go`; callback validation and replay protection [MASTER-PROMPT](MASTER-PROMPT-XPAY-PLATFORM.md) §30.
- Verified by: G11, G18 (Webhook Delivery and Retry).

### 4. Transaction uniqueness

A payment reference or transaction id maps to at most one transaction — enforced in the database, not only in application code.

- Anchors: [MASTER-PROMPT](MASTER-PROMPT-XPAY-PLATFORM.md) §10 ("Validate unique payment references"), §24 ("enforce unique references and ownership").
- Verified by: G05 (Database Migration Tests), G10, G11.

### 5. Atomic state transitions

A state transition and its ledger, projection, settlement and outbox writes commit together or not at all. No half-states; reversals are compensating entries against an append-only ledger.

- Anchors: settlement as the sole posting boundary [MASTER-PROMPT](MASTER-PROMPT-XPAY-PLATFORM.md) §22; append-only balanced entries with compensating reversals §8; [ARCHITECTURE](../xpay-platform/docs/ARCHITECTURE.md).
- Verified by: G12 (Payment State Machine), G04 (Domain Logic Tests), G08 (Integration Tests).

### 6. Amount and currency validation

Amounts are exact minor units (no floating-point money); the amount and currency must match independently verified provider evidence before posting.

- Anchors: exact monetary units [MASTER-PROMPT](MASTER-PROMPT-XPAY-PLATFORM.md) §6; "Verify authenticity, amount, currency and final status before posting" §9; precision rules §15; money conventions in [CONVENTIONS](../.planning/codebase/CONVENTIONS.md).
- Verified by: G04, G15 (OCR Slip Processing — mismatch fixtures), G16.

### 7. Merchant isolation

One merchant's data, balances, webhooks and references are never readable or writable by another. Object-level checks apply to every id in a request; operator actions are permissioned and maker-checked.

- Anchors: object-level access, IDOR and escalation controls [MASTER-PROMPT](MASTER-PROMPT-XPAY-PLATFORM.md) §30; maker-checker for sensitive admin operations §27; legacy authorization in `internal/authz` and `internal/auth`.
- Verified by: G09 (Authentication and Authorization).

### 8. Webhook auth and retry safety

Outbound webhooks are signed with per-endpoint secrets (stored encrypted, rotatable); delivery is at-least-once with safe retries, so receivers must deduplicate; delivery state is independent of payment state — a failed webhook never changes a payment, and a successful payment never implies delivery.

- Anchors: `internal/outbound/endpoints.go` and `internal/outbound/endpoints_test.go`; delivery rules in [webhooks](webhooks.md); "Do not infer webhook delivery from payment success" in `docs/design/paymux/README.md:34`.
- Verified by: G18 (Webhook Delivery and Retry).

### 9. Immutable audit evidence

Audit records are append-only. Every sensitive operation carries actor, reason and confirmation (maker-checker where required); audit rows are never updated in place, and audit evidence survives reconciliation disputes.

- Anchors: `internal/audit/audit.go` with `internal/audit/audit_test.go`; audit tables and maker-checker [MASTER-PROMPT](MASTER-PROMPT-XPAY-PLATFORM.md) §24 and §27.
- Verified by: G09, G21 (Final Verification — evidence completeness).

### 10. Sensitive-data redaction

Logs, traces, errors, documentation and knowledge bases never contain credentials, tokens, signing secrets, full bank/card data or unredacted customer payment data. Secrets live in local env files only and are never committed.

- Anchors: `internal/redact/redact.go` with its test suite (`internal/redact/pii_test.go`, `audit_secrets_redact_test.go`, `redact_hostile_test.go`); the redaction gate `s_redact` in `scripts/ci.sh:211`, run by the full gate (`scripts/ci.sh:297`); repo rules in [security](security.md).
- Verified by: G20 (Regression Tests — full-gate redaction step), G09.

### 11. Reconciliation consistency

The internal ledger reconciles against provider statements on a schedule; mismatches surface as exceptions for review — never as silent adjustments. Projections are rebuildable from the append-only ledger.

- Anchors: rebuildable projections and trial balance [MASTER-PROMPT](MASTER-PROMPT-XPAY-PLATFORM.md) §8; reconciliation before settlement claims §22; legacy packages `internal/reconcile` and `internal/recon` with tests in `internal/reconcile/reconcile_test.go` and `internal/recon/recon_test.go`; settlement boundary in [ARCHITECTURE](../xpay-platform/docs/ARCHITECTURE.md).
- Verified by: G17 (Reconciliation), G20.

## Real-money and production gate

- Real money is disabled by default and stays disabled until: the security and reconciliation gates above hold PASS verdicts with recorded evidence (see [QA-PLAN](QA-PLAN.md) G09–G12, G17, G18); sandbox-first behavior is proven for the chosen provider path (decision D01); and the owner approves jurisdiction/AML/KYC and real-money enablement (decision D06) — both in [DECISIONS-REQUIRED](../xpay-platform/docs/DECISIONS-REQUIRED.md).
- Until then: synthetic and sandbox flows only; no production payment system access; no ledger posting based on untrusted evidence alone (trust rule above).
- A gate that is BLOCKED or NOT_APPLICABLE does not count as passing this gate — record the reason instead.

## How these are checked

Verification runs through the gate table in [QA-PLAN](QA-PLAN.md): each invariant names its gates, and each gate records command, exit code and output (or a reason for a non-PASS). Never mark an invariant as verified without that record.

Related reading: [security](security.md), [webhooks](webhooks.md), [payments](payments.md), [MASTER-PROMPT](MASTER-PROMPT-XPAY-PLATFORM.md), [ARCHITECTURE](../xpay-platform/docs/ARCHITECTURE.md).
