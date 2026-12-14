# 14-06 evidence — demo invoice issuance (D06 partial approval)

*Executed 2026-12-11 on `/Volumes/M2_1TB/xdev/xPay-merge`, branch
`feat/billing-invoices-demo` (off `main` @ `4e6ae2ac`), commit
**`39b5b92e`** (7 files, +1295/−5).*

## The decision this plan executes

**D06 answered after twelve in-session asks: "ปลดออก invoice แบบ demo"** —
invoice documents are authorized in demo mode (numbers, line items,
draft→issued→paid(manual), view/download) with **no payment link and no
real capture**. Full D06 (real-money) stays open pending its evidence
package. Both decision registers + the repo-level index record the partial
approval.

## Delivered

- **`0009_invoices.sql`** — `invoices` with globally unique
  `INV-YYYYMM-xxxxxxxx` numbers, partial unique index
  `(tenant_id, period_ym) WHERE status != 'void'` (void frees the slot),
  `lines_json` snapshot, statuses `draft|issued|paid|void` with
  `issued_at` / `paid_at` / `paid_manual_by` / `notes`.
- **`xpay-db::billing`** — `valid_period_ym`, `create_invoice` (period
  validation, snapshot), tenant-scoped `get_invoice`/`list_invoices`,
  `live_invoice_for_period`, guarded `issue_invoice` (draft→issued),
  `pay_invoice` (issued→paid, **manual actor** — never a processor
  reference), `void_invoice` (draft|issued→void with reason in notes).
- **`xpay-api::billing`** — `GET/POST /billing/invoices`,
  `GET /billing/invoices/{id}`, `POST …/issue`, `…/pay`, `…/void`
  (reason required), `GET …/document` (text/plain render with the DEMO
  footer). Owner/admin membership gate on every route; cross-tenant → 404;
  every invoice JSON carries `payment.capture = "disabled"` with an
  explanatory note.
- **openapi** — 6 paths (27 total on this branch) spelling out the
  no-capture semantics per operation.
- **Tests**
  - db `invoice_lifecycle_create_issue_pay_void` (**both engines**):
    number shape, duplicate-period unique violation, malformed period
    rejected, issue/re-issue guard, pay/refuse-double-pay, **paid refuses
    void**, cross-tenant read = None.
  - contract `invoice_demo_lifecycle` (16 → **17**): draft with 5
    snapshotted lines (plan_fee + 4 metered), `total=0` on free plan,
    `payment.capture=disabled` and no `payment_url`/`card_number` anywhere
    in the payload, duplicate period 409, bad period 422, foreign
    single-read/issue 404, **B's own list = empty (no leak)**, status
    machine (issue→pay, both double-attempts 409), paid-void 409, manual
    actor uuid recorded, document contains number/TOTAL/DEMO footer, void
    with reason (empty reason 422) frees the period slot for a new draft.

## Gates (commands, exit codes)

| # | Gate | Command | Exit | Result |
| --- | --- | --- | --- | --- |
| 1 | fmt | `cargo fmt --all --check` | **0** | no diff |
| 2 | clippy | `cargo clippy --workspace --all-targets -- -D warnings` | **0** | no warnings |
| 3 | SQLite | `cargo test --workspace` | **0** | **73 tests passed, 0 failed** (contract 17, billing db 6, …) |
| 4 | PG serial | `XPAY_TEST_PG_URL=… cargo test -p xpay-db -- --test-threads=1` | **0** | 6 binaries ok — `invoice_lifecycle` ran on PostgreSQL 17 |

## Still open (by decision, not by silence)

- **Full D06** — real-money capture: remains blocked pending the
  evidence package (owner's partial approval explicitly excludes it).
- Push orders: this branch (`39b5b92e`) and
  `feat/phase03-auth-contracts` (4 commits) are both local.


---

## Post-merge UAT deployment (owner order: "push/merge deploy UAT", 2026-12-11)

### Push/merge (all verified with `git ls-remote`)

| Ref | Result |
| --- | --- |
| `origin/main` | `4e6ae2ac → 3790f658` — merged `feat/phase03-auth-contracts` (4 slices) **and** `feat/billing-invoices-demo` (`39b5b92e`); contract.rs conflict resolved by keeping the Phase 03 test set and appending the invoice test (**21/21 green before the merge commit**) |
| `origin/feat/phase03-auth-contracts` | pushed, `8d79cdcc` |
| `origin/feat/billing-invoices-demo` | pushed, `39b5b92e` |

Merged-main gates: fmt **0**, clippy **0**, SQLite **84/84**, PG-serial
**30/30**.

### UAT stack deploy

- Project **`xpay-uat`**, built from the merged tree
  (`/Volumes/M2_1TB/xdev/xPay-merge/xpay-platform`), host port
  **18092** (18080 = owner hub, 18081 = paymux dev, 18091 = xpay-saas
  demo — all untouched), fresh volume.
- Verified: `health=200`, `ready=200`, worker polling, `_sqlx_migrations`
  = **1–9** (tenancy, billing, invites, MFA, KYC, invoices), api/worker
  images built from `3790f658`.
- `ALLOW_ROLE_ON_REGISTER=true` added to the UAT api override (matches the
  QA account table in docs/UAT-GUIDE §2.8).

### Live UAT smoke on `http://127.0.0.1:18092` (real HTTP)

All checks passed after fixing two **smoke-script** bugs (tenant role
`operator` sent where `member` belongs; a hand-rolled base32 decoder that
did not pack 5-bit groups — the server/RFC vector was right all along,
proven by the RFC6238 check returning 287082 with stdlib `b32decode`):

| Area | Checks |
| --- | --- |
| Identity | register→confirm→activate (`t_` tenant) → `/me` 200 |
| Tenancy | member add 201 · B default read 404 · member+customer header 403 (RBAC) · **operator member header read 200** · bad `X-Tenant-ID` 403 · A own read 200 |
| Billing | set pro 200 · invoice-preview total 99900 · draft create · `INV-202612-` number · `payment.capture=disabled` · issue 200 · manual pay 200 · document contains `DEMO DOCUMENT` |
| MFA | setup 200 · confirm with real TOTP 200 · login → `mfa_required=true` · verify 200 → session `/me` 200 · disable 200 → plain login (no challenge) |
| Password reset | request → **202** (anti-enumeration shape) |
| KYC | submit 200 · re-submit 409 |

Earlier rounds of the same smoke also confirmed: invoice duplicate 409,
foreign invoice 404, quota 402 (from the cycle-1 smoke), frozen/role
gates covered by the contract suite (21/21).

**UAT verdict: deployed and green on merged `main` @ `3790f658`.**
