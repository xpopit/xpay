# AutoPeer cross-reference — operation matrix

Phase 01 deliverable. One row per AutoPeer operation **actually documented
in** [GAP-ANALYSIS](GAP-ANALYSIS.md) § "AutoPeer manual review"; nothing is
added from memory, from the manuals themselves beyond what GAP-ANALYSIS
records, or from PayMux. Every unresolved cell is marked **awaiting-D01**.

## Sources

- **GAP-ANALYSIS § AutoPeer manual review** (the operation list this matrix
  is bounded by):
  - Customer manual bullet — deposit pending, deposit creation/status, slip
    upload, withdrawal, transfer cancellation, inbound deposit/withdrawal
    callbacks; "Use documented references to construct an adapter contract."
    ([AutoPeer API Integration Manual](https://drive.google.com/open?id=15QJsm2wX3zKIMczIzM374N3aCD0YDb5a))
  - BO manual bullet — deposit reporting, transaction information,
    withdrawal management, timeouts, credit reporting and credit changes;
    "Use reporting for reconciliation and restrict operator mutation paths
    to separately approved workflows."
    ([AutoPeer BO API Integration Manual](https://drive.google.com/open?id=1YvLH51RSNMM7o12P0leGLN2Tv-B9rWq6))
  - Open questions bullet — final statuses/amounts, operator-credit effects
    of matched transfers and manual withdrawals, callback authenticity and
    replay prevention in the approved sandbox; cancellation and timeout
    states need explicit mapping before any hold can be released.
- **MASTER-PROMPT §9** (AutoPeer: verified operations only; map internal,
  provider, subtransaction, settlement and ledger IDs; verify authenticity,
  amount, currency and final status before posting), **§10** (deposit
  states), **§11** (withdrawal lifecycle).
- **Decision register** [DECISIONS-REQUIRED.md](DECISIONS-REQUIRED.md) —
  **D01**: "Confirm applicable versions of both located AutoPeer manuals,
  supply sandbox access and approve final payment verification rules."
  Blocks AutoPeer implementation and provider E2E.

## Legend

| Mark | Meaning |
| --- | --- |
| **awaiting-D01** | Unresolved; may not be implemented or enabled against the provider until D01 closes. |
| *(candidate)* | Mapping inferred from MASTER-PROMPT but **not** confirmed by GAP-ANALYSIS; stays unconfirmed until D01. |
| *(not recorded)* | GAP-ANALYSIS does not record a section number/anchor for the manual; nothing is invented. |

## Matrix

| # | Operation (as documented in GAP-ANALYSIS) | Manual section | Internal mapping | Finality semantics | Still open (D01) |
| --- | --- | --- | --- | --- | --- |
| 1 | Deposit pending | Customer manual — section anchor **not recorded** (GAP-ANALYSIS names the operation only) → **awaiting-D01** for the confirmed manual version and section | Candidate position: deposit in the §10 pre-verification states (`CREATED`, `PENDING_PAYMENT`); IDs per §9 (internal + provider) → **awaiting-D01** for exact state mapping | Which provider "pending" statuses are non-final and how long a pending deposit may hold funds is open (GAP-ANALYSIS: which statuses/amounts are final) → **awaiting-D01** | Manual version + section; final statuses; sandbox access |
| 2 | Deposit creation/status | Customer manual — section anchor **not recorded** → **awaiting-D01** | §10 full state list: `CREATED`, `PENDING_PAYMENT`, `VERIFYING`, `PARTIALLY_CONFIRMED`, `CONFIRMED`, `COMPLETED`, `FAILED`, `EXPIRED`, `CANCELLED`, `ON_HOLD`; unique payment reference; "post only verified payments"; ID mapping per §9 (internal, provider, subtransaction, settlement, ledger) | Provider status → internal state mapping, and which provider statuses/amounts are final, unconfirmed → **awaiting-D01** (GAP-ANALYSIS open question) | Final statuses; final amounts; sandbox access; manual version |
| 3 | Slip upload | Customer manual — section anchor **not recorded** → **awaiting-D01** | *(candidate)* slip upload feeds `VERIFYING` (§10) — inferred from the state name, **not** confirmed by GAP-ANALYSIS → **awaiting-D01** | What slip evidence counts as verified (amount/reference match rules) is a final-payment-verification rule → **awaiting-D01** | Approved verification rules; sandbox access; replay prevention on re-uploads |
| 4 | Withdrawal | Customer manual — section anchor **not recorded** → **awaiting-D01** | §11 lifecycle: verify eligibility → reserve → screen → submit → verify → settle; partial settlement, timeout, review, cancellation, reconciliation; holds stay while provider status is uncertain; ID mapping per §9. §11 does **not** enumerate state names — value set belongs to STATE-MACHINES → **awaiting-D01** where provider-fed | Which provider withdrawal statuses are final and when a hold may be released → **awaiting-D01** (GAP-ANALYSIS: cancellation/timeout mapping before hold release; final statuses) | Final statuses; hold-release mapping; sandbox access; manual version |
| 5 | Transfer cancellation | Customer manual — section anchor **not recorded** → **awaiting-D01** | §10 `CANCELLED` exists as a state; cancellation handling also appears in §11 for withdrawals. Exact transition rules **not recorded** in GAP-ANALYSIS → **awaiting-D01** | "The manuals describe cancellation and timeout states, which require explicit mapping before any hold can be released" (GAP-ANALYSIS) → **awaiting-D01** | Cancellation/timeout state mapping; hold-release rules; sandbox access |
| 6 | Inbound deposit callback | Customer manual — section anchor **not recorded** → **awaiting-D01** | Provider → XPay notification feeding deposit status; §9 requires verifying **authenticity, amount, currency and final status before posting**; posting itself only via settlement (ADR-0001). Event/dedup handling per §23 outbox/inbox + idempotency | Callback authenticity and replay prevention in the approved sandbox are explicitly open (GAP-ANALYSIS) → **awaiting-D01**; a callback must never be treated as final until its status mapping is approved | Callback authenticity; replay prevention; final statuses; sandbox access |
| 7 | Inbound withdrawal callback | Customer manual — section anchor **not recorded** → **awaiting-D01** | Same verification gate as #6 (§9: authenticity, amount, currency, final status before posting) applied to withdrawal status; §11 holds stay while provider status is uncertain | Same open questions as #6 → **awaiting-D01** | Callback authenticity; replay prevention; final statuses; sandbox access |
| 8 | Deposit reporting | BO manual — section anchor **not recorded** → **awaiting-D01** | Input to reconciliation (§11 reconciliation, §9 reconciliation; QA gate G17 Reconciliation). Read-only use for reporting; operator mutation paths restricted to separately approved workflows (GAP-ANALYSIS) | Reported amounts/statuses feed reconciliation only after their finality is approved → **awaiting-D01** | Final statuses/amounts; how reporting interacts with operator credit; sandbox access; manual version |
| 9 | Transaction information | BO manual — section anchor **not recorded** → **awaiting-D01** | Read-side mapping onto internal, provider, subtransaction, settlement and ledger IDs (§9) for reconciliation views (§27 admin settlements/ledger/reconciliation) → **awaiting-D01** for field-level mapping | Finality of reported transaction rows unconfirmed → **awaiting-D01** | Field-level mapping; final statuses; manual version |
| 10 | Withdrawal management | BO manual — section anchor **not recorded** → **awaiting-D01** | Operator-side counterpart of #4; **restrict operator mutation paths to separately approved workflows** (GAP-ANALYSIS) — no mutation path may ship on this row alone; maker-checker + audit required for sensitive operations (MASTER-PROMPT §27) | Operator actions must not outrun provider finality → **awaiting-D01** | Approved mutation workflow; final statuses; sandbox access; manual version |
| 11 | Timeouts | BO manual — section anchor **not recorded** → **awaiting-D01** | §10 `EXPIRED` and §11 timeout handling are the internal homes; exact transition rules **not recorded** → **awaiting-D01** | "Cancellation and timeout states … require explicit mapping before any hold can be released" (GAP-ANALYSIS) → **awaiting-D01** | Timeout state mapping; hold-release rules; manual version |
| 12 | Credit reporting | BO manual — section anchor **not recorded** → **awaiting-D01** | Reconciliation input for operator credit (reporting side of #8/#9); no posting authority — only settlement posts (ADR-0001) → **awaiting-D01** for how reported credit relates to internal balances | "How matched transfers and manual withdrawals affect operator credit" is an explicit open question (GAP-ANALYSIS) → **awaiting-D01** | Operator-credit effect rules; final statuses; sandbox access; manual version |
| 13 | Credit changes | BO manual — section anchor **not recorded** → **awaiting-D01** | Any change that moves value must be expressed as a settlement command with balanced ledger entries (ADR-0001, §8); operator mutation restricted to separately approved workflows (GAP-ANALYSIS) → **awaiting-D01** | Same open question as #12 plus finality of the change itself → **awaiting-D01** | Operator-credit effect rules; approved mutation workflow; final statuses; manual version |

## What "awaiting-D01" concretely covers

D01 sub-items (decision register D01 + GAP-ANALYSIS open-questions bullet),
all currently open:

1. **Sandbox access** — authorized AutoPeer sandbox for both manuals'
   paths; no provider call is made without it.
2. **Callback authenticity** — how inbound deposit/withdrawal callbacks
   (rows 6–7) are authenticated before any state advances.
3. **Final statuses** — which provider statuses and amounts are final
   (rows 1–2, 4, 6–9, 12–13); matched transfers and manual withdrawals →
   operator credit (rows 12–13).
4. **Replay prevention** — duplicate/replayed callbacks and requests are
   detected and never posted twice (rows 6–7; MASTER-PROMPT §23 dedup,
   §30 replay protection).
5. **Manual versions + sections** — confirm the applicable versions of
   both located manuals; GAP-ANALYSIS records no section anchors, so every
   "Manual section" cell above stays **not recorded** until D01 supplies
   them.
6. **Cancellation/timeout mapping** — explicit state mapping before any
   hold can be released (rows 5, 11, and hold release in row 4).

## Operating rules (from the sources, binding until D01 closes)

- Implement **only** verified API and BO operations for deposits, slips,
  withdrawals, partial settlement, cancellation, timeout, callbacks and
  reconciliation (MASTER-PROMPT §9) — and verification of authenticity,
  amount, currency and final status happens **before posting** (§9); posting
  is settlement-exclusive (ADR-0001).
- Use the documented references from these operations to construct the
  adapter contract (GAP-ANALYSIS customer-manual bullet).
- Use BO **reporting** for reconciliation; restrict operator mutation paths
  (rows 10, 13) to separately approved workflows (GAP-ANALYSIS BO-manual
  bullet).
- Provider enablement additionally requires approved manual versions,
  authorized sandbox and verified reconciliation (ARCHITECTURE.md delivery
  constraints). Until then every row above is **awaiting-D01** and the
  provider adapter stays disabled; live money is off by default
  (MASTER-PROMPT §37).
