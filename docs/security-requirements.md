# Security requirements for the payment platform

These requirements govern the xPay payment platform. They extend the approved
brief in `docs/MASTER-PROMPT-XPAY-PLATFORM.md` (sections on Admin web,
Security and compliance, Settlement, Events and Deployment) and the architecture
direction in `xpay-platform/docs/ARCHITECTURE.md`. This file states requirements
for the platform; the related reading at the end describes current behavior of
the existing hub.

## Environment and authorization scope

- **Sandbox-first.** Development, integration work and all automated tests run
  against provider sandboxes, local fakes or synthetic data. Ordinary
  development never touches production payment systems.
- **No production payment system access without explicit authorization.**
  Access to production payment systems — live provider keys, production
  dashboards, settlement or ledger administration — requires explicit,
  recorded authorization from the system owner, naming the person, the purpose
  and the duration. Standing, shared or ambient production access is not
  granted.
- **Real money disabled by default.** Deployments ship with live-money
  settlement, wagering and unapproved payout/commission policies switched off.
  Enabling real money requires licensing and compliance approval recorded as a
  decision, and applies only to the deployment that needs it. Demo and sandbox
  credits are non-redeemable.
- Production rollout stays gated on the applicable approvals from the brief;
  providers, games and policies without approval evidence remain disabled.

## Authentication and authorization

### JWT direction

- API and web clients authenticate with JWTs. Every request validates the
  signature against a pinned algorithm set (reject `alg=none` and unknown
  algorithms), plus issuer, audience and expiry, before any handler runs.
  Expired, malformed or replayed-from-another-context tokens are rejected.
- Access tokens are short-lived; refresh is bound to the server-side session
  and revocable. Operator consoles require MFA, per the brief.
- Tokens carry identity and session context only — never secrets, credentials
  or entitlement blobs that would let the client bypass server-side checks.

### RBAC direction

- Authorization is role- and permission-based (RBAC), enforced server-side on
  every request. Permissions are explicit, least-privilege and versioned; the
  permission matrix is covered by the security/RBAC QA gate (G10 in the
  brief's QA order).
- Hiding a control in the UI is cosmetic only; the API re-checks the
  permission on each call, and unknown permissions deny by default.
- Granting, changing or revoking roles is a sensitive operator mutation and
  follows the maker-checker rule below.

### Merchant isolation

- Every wallet, payment, order, ledger and audit read or write is scoped to
  its owning merchant/entity at the data layer (object-level access), not only
  through UI filters. Cross-merchant access is denied by default.
- Identity, merchant binding and permission checks are re-validated on every
  financial command; a valid token for merchant A never authorizes merchant
  B's objects. IDOR and cross-tenant authorization cases are explicit test
  targets.

### Maker-checker for operator mutations

- Sensitive operator (admin) mutations use maker-checker: one authorized
  operator proposes (the maker), a second, different authorized operator
  approves (the checker), and the maker cannot approve their own request.
- Scope: anything that moves money or changes trust — payouts, settlement and
  ledger administration, role and permission changes, merchant configuration,
  provider credential changes, webhook endpoint changes and replays, and key
  rotation.
- Each request records initiator, approver, reason, timestamp and the exact
  change; rejections are recorded too. All of it lands in the immutable audit
  trail.

## Webhook authentication and retry safety

The signing scheme already documented in [webhooks](webhooks.md) is the
baseline for platform webhook authentication:

- Each endpoint has its own signing secret (`whsec_`-prefixed). Deliveries are
  signed with HMAC-SHA256 over `id.timestamp.` followed by the exact raw
  request bytes, and sent in the `webhook-id`, `webhook-timestamp` and
  `webhook-signature` (`v1,…`) headers. Receivers verify against the raw body
  with constant-time comparison and a bounded timestamp tolerance (the hub's
  own verifier uses five minutes), and authenticate before acting on any
  payload.
- Signing secrets stay on the receiver's backend. They never appear in URLs,
  query strings, logs, docs, knowledge bases or delivery history; delivery
  history keeps request and response bodies but never signing headers or
  secrets.
- **Retry safety.** Delivery is at-least-once: transport failures and non-2xx
  responses are retried on the documented schedule, and manual replay re-sends
  the original event with the same `webhook-id`. Receivers must therefore
  persist each event durably before returning 2xx, and process idempotently —
  deduplicating by `(endpoint/application context, webhook-id)` and also by
  the underlying payment/business ID, because manually queued status events
  carry a new event ID for the same payment.
- Manual webhook replay and status sends are permission-gated and audited on
  the sender side (existing behavior: they require the webhook replay
  permission and are recorded).
- The platform's event pipeline keeps the brief's delivery guarantees:
  durable subscriptions, outbox/inbox, explicit acknowledgments, retry,
  dead-letter handling, replay, versioning and backpressure, with event and
  aggregate IDs, versions and correlation on every message.

## Replay and duplicate protection

- **Idempotency keys on financial commands.** Every state-changing financial
  API call carries an explicit idempotency key. The key and its result are
  persisted together; a replayed request returns the stored outcome instead of
  executing again.
- **Settlement validates before posting.** The settlement boundary — the only
  authorized posting path — checks command validity, authority, persisted
  idempotency, allowed state transition and available funds before atomically
  posting ledger entries, projections and the transactional outbox. Duplicate
  commands and replays stop there.
- **Webhook and event dedupe.** Inbox dedupe keys are scoped per consumer so
  one consumer's key cannot suppress another's work; event replay preserves
  event and aggregate IDs and versions so consumers can recognize repeats.
- **State machines and uniqueness.** Payment and ledger transitions are
  guarded by allowed-transition checks and database uniqueness constraints
  (at most one settled outcome per operation), so double-posting and
  double-spend attempts fail at the storage layer, not only in application
  logic. Reversals append compensating entries; history is never edited in
  place.
- **Research paths.** Any ZK/experimental path uses replay protection with
  versioned circuits and keys, keeps private witnesses out of logs, and moves
  only synthetic, non-redeemable credits — never settlement value.

## Sensitive-data redaction

- **Never store credentials, bank secrets, tokens or unredacted customer
  payment data in docs, planning notes, agent or knowledge bases, examples,
  issues or PR text.** This includes API keys, webhook signing secrets, private
  keys, passwords, connection strings, full payment-instrument numbers, bank
  account credentials and raw KYC documents. Use placeholders and redacted
  excerpts only.
- Logs, traces, metrics, dashboards and support exports redact secrets and
  private data (the brief's Observability section requires this). Error
  messages, debug output and panic reports never include tokens or payment
  instrument data.
- Test fixtures and examples ship fake values only. Real-looking values belong
  at most in ignored local `.env` files (see below); CI scans the full history
  for leaked secrets (the gitleaks `secrets` job with a reviewed
  `.gitleaksignore`).
- Redaction is deny-by-default: fields are excluded from telemetry and
  documents unless explicitly classified as safe to record.

## Audit-trail immutability

- Audit records are append-only. The application exposes no update or delete
  path for them, and storage is structured so records cannot be quietly
  rewritten — append-only tables, restricted database roles and a defined
  retention policy.
- Every audit entry carries actor, role, action, target, the change (before and
  after, or the exact payload), reason for maker-checker items, timestamp and
  correlation ID. Entries are written in the same transaction as the change
  they describe wherever the store allows it.
- Audit history survives retries, replays and rollbacks, is exportable for
  review, and is itself access-controlled: only designated auditor roles read
  it, and reads of sensitive scopes are audited.
- Financial truth follows the same rule: ledger entries are append-only with
  compensating reversals; neither ledger nor audit history is edited in place.

## Secrets handling

- Real secrets live in local environment files (`.env`, `.env.test`), which
  are git-ignored. Only templates (`.env.example`, `.env.test.example`) are
  committed, and they contain placeholders, never real values.
- **Never commit provider keys, exchange or API credentials, webhook signing
  secrets, private keys or database passwords** — not in code, configuration,
  docs or history. The CI `secrets` job runs gitleaks over the whole history
  and fails the gate on anything outside the reviewed ignore list.
- Secrets are injected through environment or secret-management tooling at
  deploy time, scoped per service, rotated on a schedule and on suspected
  exposure, and never printed to logs or support bundles.
- Dashboard and API credentials follow the existing rules in the related
  reading: sensitive actions re-prompt once the session ages out, remembered
  sessions cannot mint API keys or change roles, and API keys stay on backend
  systems with explicit scopes (payout scopes named even on otherwise
  unscoped keys).

## Related reading

- [Security and trust boundaries](security.md) — listener separation, master
  key and stored credentials, dashboard access, OIDC sign-in, hosted pages and
  backups for the existing hub.
- [Security audit, October 2026](security-audit.md) — threat model, findings
  and re-audit evidence for the existing hub.
- [Webhooks and event delivery](webhooks.md) — signature verification steps,
  retry schedule, replay semantics and reference receivers.
- [Access control](access-control.md) — roles, permissions and sensitive-action
  rules in the existing product.
- `docs/PAYMENT-INVARIANTS.md` — the payment invariants (idempotency, state
  transitions, balance and settlement rules) that this document must uphold
  together with.
