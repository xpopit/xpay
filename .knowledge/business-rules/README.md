# Business Rules Knowledge

Seed entries for xPay platform business rules. Every entry is drawn only from the two approved source documents below and cites its source path (with section/line) so it can be re-checked.

Allowed sources for this directory:

- `docs/MASTER-PROMPT-XPAY-PLATFORM.md` — the 40-section approved brief (verified: 40 numbered sections, lines 5-44).
- `xpay-platform/.planning/REQUIREMENTS.md` — requirement IDs AUD-01 through UAT-01 mapped to phases (verified: 14 requirement rows, lines 5-18).

No credentials, secrets, or customer data. Date column uses the knowledge-base seed date.

## Index

| ID | Title | Source | Date |
| --- | --- | --- | --- |
| BR-001 | Settlement is the sole authorized posting boundary | `docs/MASTER-PROMPT-XPAY-PLATFORM.md` §22; `xpay-platform/.planning/REQUIREMENTS.md` FIN-01 | 2026-12-06 |
| BR-002 | Asset and ledger rules: exact units, funded issuance, balanced append-only entries | `docs/MASTER-PROMPT-XPAY-PLATFORM.md` §6, §8 | 2026-12-06 |
| BR-003 | Sandbox-first: real money off, production data read-only, non-redeemable sandbox credits | `docs/MASTER-PROMPT-XPAY-PLATFORM.md` §3, §21, §33, §37 | 2026-12-06 |
| BR-004 | Buyback and commission constraints: no guaranteed returns, plans disabled pending approval | `docs/MASTER-PROMPT-XPAY-PLATFORM.md` §17, §18 | 2026-12-06 |
| BR-005 | P2P deadline is backend-owned; mark-paid cannot release escrow | `docs/MASTER-PROMPT-XPAY-PLATFORM.md` §13 | 2026-12-06 |
| BR-006 | Ordered QA gates G01-G18 with evidence before advancing (older numbering; current repo numbering is G01–G21 — see entry note) | `docs/MASTER-PROMPT-XPAY-PLATFORM.md` §31; `xpay-platform/.planning/REQUIREMENTS.md` QA-01 | 2026-12-06 |

## Entries

### BR-001 — Settlement is the sole authorized posting boundary

Settlement validates command, idempotency, transition and funds, then atomically posts ledger, projection, settlement and outbox. In admin workflows, balances change only through settlement.

- Source: `docs/MASTER-PROMPT-XPAY-PLATFORM.md:26` (§22 Settlement: "Sole authorized posting boundary…"); `docs/MASTER-PROMPT-XPAY-PLATFORM.md:31` (§27 Admin web: "Balances change through settlement.").
- Requirement link: `xpay-platform/.planning/REQUIREMENTS.md:9` — FIN-01 "Post balanced, idempotent settlements with rebuildable projections." (Phase 04).

### BR-002 — Asset and ledger rules: exact units, funded issuance, balanced append-only entries

Tokens use exact monetary units, funded issuance, explicit redeemability and a versioned conversion policy. The ledger keeps append-only balanced entries per asset with compensating reversals, idempotency, trial balance, statements and rebuildable AVAILABLE/RESERVED/LOCKED/PENDING projections; negative balances are prevented and authorized supply is reconciled.

- Source: `docs/MASTER-PROMPT-XPAY-PLATFORM.md:10` (§6 Tokens); `docs/MASTER-PROMPT-XPAY-PLATFORM.md:12` (§8 Ledger).

### BR-003 — Sandbox-first: real money off, production data read-only, non-redeemable sandbox credits

Engineering rules state production data is read-only. The game sandbox uses non-redeemable sandbox credits with explicit asset policies, real-money wagering is gated on licensing and compliance approval, integration tests use authorized provider sandboxes, and deployment keeps real money disabled by default. ZK research uses synthetic non-redeemable credits only, with experimental proofs kept outside settlement.

- Source: `docs/MASTER-PROMPT-XPAY-PLATFORM.md:7` (§3 Engineering rules: "Production data is read-only."); `docs/MASTER-PROMPT-XPAY-PLATFORM.md:25` (§21 Game sandbox); `docs/MASTER-PROMPT-XPAY-PLATFORM.md:37` (§33 Integration tests: "Use authorized provider sandboxes."); `docs/MASTER-PROMPT-XPAY-PLATFORM.md:41` (§37 Deployment: "Real money disabled by default."); `docs/MASTER-PROMPT-XPAY-PLATFORM.md:24` (§20 ZK research).

### BR-004 — Buyback and commission constraints: no guaranteed returns, plans disabled pending approval

Buyback is voluntary with ownership checks and excludes guaranteed returns, compulsory purchases and recruitment-funded returns; cross-team trades route through P2P. Commissions are funded from realized eligible revenue under approved versioned plans; plans stay disabled pending business and legal approval.

- Source: `docs/MASTER-PROMPT-XPAY-PLATFORM.md:21` (§17 Buyback); `docs/MASTER-PROMPT-XPAY-PLATFORM.md:22` (§18 Commission).

### BR-005 — P2P deadline is backend-owned; mark-paid cannot release escrow

The backend owns the ten-minute deadline. A mark-paid action cannot release escrow; unverified expiry routes to review or dispute. Escrow prevents overselling, double mutation and settlement while disputed.

- Source: `docs/MASTER-PROMPT-XPAY-PLATFORM.md:17` (§13 P2P); `docs/MASTER-PROMPT-XPAY-PLATFORM.md:18` (§14 Escrow).

### BR-006 — Ordered QA gates G01-G18 with evidence before advancing

QA runs in fixed order: G01 code index, G02 static analysis, G03 Rust unit, G04 domain, G05 database, G06 API contract, G07 GraphQL, G08 frontend unit, G09 frontend component, G10 security/RBAC, G11 idempotency, G12 concurrency, G13 business flow, G14 reconciliation, G15 browser E2E, G16 performance, G17 regression, G18 final verification. Failures are fixed and rerun before advancing.

- Source: `docs/MASTER-PROMPT-XPAY-PLATFORM.md:35` (§31 QA order).
- Requirement link: `xpay-platform/.planning/REQUIREMENTS.md:17` — QA-01 "Execute G01-G18 and browser E2E-001-030 with evidence." (Phases 00-12).
- Numbering note (repository annotation, 2026-12-07): MASTER-PROMPT §31 numbers the pipeline G01–G18; the current repository numbering is fixed at G01–G21 (G21 = Final Verification) per `docs/QA-PLAN.md`, section "Reconciliation with repository brief". The rule itself — fixed order, evidence before advancing — is unchanged.
