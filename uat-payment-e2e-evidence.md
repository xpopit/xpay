# UAT Payment E2E Evidence — Task #11

**Date:** 2026-12-10 (Asia/Bangkok) · **Sandbox only:** dev/development mode, throwaway SQLite at `frontend/.e2e/hub-data/`, 2FA skipped via `PAYMUX_DEV_SKIP_2FA=true`. No real money, no production systems touched.

## 1. Payment-flow e2e (framework: e2e skill / `bun x e2e run` from `frontend/`)

Test file: `frontend/tests/payment-uat.e2e.ts` (new) — drives the live hub at `http://127.0.0.1:8094` started by `scripts/e2e-hub.sh`.

**Command:**
```
cd frontend && /Users/xpop/.bun/bin/bun x e2e run tests/payment-uat.e2e.ts
```
**Run id:** `01a25f86-0f5a-7ba1-a732-ef7eac898e10` · **Exit code: 0** · model `xi.chat/mimo-v2.6-flash`

**Verbatim output (tail):**
```
 ✓ target "web" command at http://127.0.0.1:8094/ reused 12ms
   ✓ |web| tests/payment-uat.e2e.ts > sign in as the UAT owner 1.97s
   ✓ |web| tests/payment-uat.e2e.ts > uat-payment > owner lands on the dashboard overview 293ms
   ✓ |web| tests/payment-uat.e2e.ts > uat-payment > seeded payment timeline renders its failure detail 310ms
   ✓ uat-payment > payments list shows seeded payments > agent.assert "the payments list page shows a table or list of payments with amounts —…" 4.52s · 1 model call
 ✓ |web| tests/payment-uat.e2e.ts (4 tests) 7.36s ai 9.8k tokens · 100% cached
 Test Files  1 passed (1)
      Tests  4 passed (4)
E2E_EXIT=0
```

### Per-flow pass/fail table

| # | Flow | Check | Result |
|---|------|-------|--------|
| 1 | Sign-in setup (owner fixture) | login form → lands on `/dashboard/(overview)?`, session saved | **PASS** (1.97s) |
| 2 | Dashboard overview | `/dashboard/overview` heading visible | **PASS** (293ms) |
| 3 | Payment detail / timeline (happy path) | `/dashboard/payments/pay_e2e_tries` → `.payment-timeline` visible + contains `insufficient funds` (locator assertions) | **PASS** (310ms) |
| 4 | Payments list | `/dashboard/payments` → agent.assert: table/list of payments with amounts | **PASS** (4.52s, 1 model call) |
| — | Deposit flow (examples/deposit-withdraw-sandbox) | standalone Go demo app, not a hub flow | **NOT RUN** — out of scope for hub e2e; run via `go test ./examples/deposit-withdraw-sandbox/` separately |
| — | Withdraw / transfer / PromptPay | no dashboard UI flow in this checkout; PromptPay is Go-level (`go test ./pkg/hub -run TestPromptPayEndToEnd`) | **NOT RUN** — no UI surface to drive via e2e framework on :8094 |
| — | Real provider charge (Stripe/PayU/etc.) | requires live provider sandbox credentials | **NOT RUN** — no provider sandbox wired (hard constraint: sandbox only) |

Intermediate failures during development (all fixed, honest record): `COLLECTION_ERROR` ×3 (test file API misuse: Playwright-style `page` fixture, un-mangled password literal, non-destructured fixtures), `ASSERTION_INCONCLUSIVE` ×2 (session not persisted — fixed with `test.setup` + `session.save`), `MODEL_OUTPUT_INVALID: unknown protocolVersion` ×1 (transient model glitch — replaced with deterministic locator assertion), `screen.locator is not a function` ×1 (used `browser.locator`).

## 2. UAT users — 10 accounts provisioned & login-verified

**Provision command** (run with `frontend/.e2e/hub-bin/paymux`, `PAYMUX_DATA_DIR=frontend/.e2e/hub-data`, `PAYMUX_MASTER_KEY` from `frontend/.e2e/hub-data/master.key`):
```
printf '<password>\n' | ./frontend/.e2e/hub-bin/paymux user create --email uatNN@uat.xpay.test --role operator --password-stdin
```
**Exit code: 0 for all 10** (each printed `created operator uatNN@uat.xpay.test (usr_…)` + one-time enrolment code).

**Payment seed command:**
```
CGO_ENABLED=0 go build -o /tmp/paymux-e2eseed-uat ./cmd/paymux-e2eseed && PAYMUX_DATA_DIR=frontend/.e2e/hub-data /tmp/paymux-e2eseed-uat
```
**Exit code: 0** — output `SEED_OK` (payments, ledger, failed-payment timeline, webhooks seeded).

**Login verification** (scripted curl: GET login → extract CSRF → POST credentials → follow to `/dashboard/`):
```
TOTAL pass=10 fail=0
```
| Account | Password (UAT-only throwaway) | Login result |
|---------|-------------------------------|--------------|
| uat01@uat.xpay.test | uat-pay-2026-01 | PASS → http://127.0.0.1:8094/dashboard/ |
| uat02@uat.xpay.test | uat-pay-2026-02 | PASS → http://127.0.0.1:8094/dashboard/ |
| uat03@uat.xpay.test | uat-pay-2026-03 | PASS → http://127.0.0.1:8094/dashboard/ |
| uat04@uat.xpay.test | uat-pay-2026-04 | PASS → http://127.0.0.1:8094/dashboard/ |
| uat05@uat.xpay.test | uat-pay-2026-05 | PASS → http://127.0.0.1:8094/dashboard/ |
| uat06@uat.xpay.test | uat-pay-2026-06 | PASS → http://127.0.0.1:8094/dashboard/ |
| uat07@uat.xpay.test | uat-pay-2026-07 | PASS → http://127.0.0.1:8094/dashboard/ |
| uat08@uat.xpay.test | uat-pay-2026-08 | PASS → http://127.0.0.1:8094/dashboard/ |
| uat09@uat.xpay.test | uat-pay-2026-09 | PASS → http://127.0.0.1:8094/dashboard/ |
| uat10@uat.xpay.test | uat-pay-2026-10 | PASS → http://127.0.0.1:8094/dashboard/ |

Role: `operator` (payment-ops level; admin reserved for owner@example.com). These are UAT-only throwaway credentials recorded here only — never commit them to git; never reuse real user credentials. In production-like UAT, each user's enrolment code (shown once at creation) is delivered out-of-band; dev mode here skips 2FA.

## 3. UAT handoff notes

- **Start UAT environment:**
  ```
  cd frontend && bash scripts/e2e-hub.sh
  ```
  Builds hub + dashboard (cached), seeds once (owner/Demo/FX), serves at **http://127.0.0.1:8094** (internal diagnostics :8194). Data dir: `frontend/.e2e/hub-data/` (SQLite; master key `frontend/.e2e/hub-data/master.key` — keep private).
- **Admin login:** `owner@example.com` / `correct horse battery` (dev seed fixture).
- **UAT accounts:** `uat01–uat10@uat.xpay.test`, passwords `uat-pay-2026-01…10` (table above), stored in this evidence file only + the hub's SQLite user table.
- **Run payment e2e:** `cd frontend && bun x e2e run tests/payment-uat.e2e.ts` (hub must be up; `reuseExisting: true` in `e2e.config.ts`).
- **Flows NOT RUN (honest):** deposit/withdraw sandbox demo (`examples/deposit-withdraw-sandbox` — standalone Go app, not hub); PromptPay/transfer (Go-level test only, no UI on :8094); real provider charges (no sandbox credentials wired; hard constraint forbids touching real money).
- **Cleanup:** hub process killed after verification; ports 8094/8194 verified free (`lsof` exit 1, curl → 000 refused). No e2e MCP session left open.

## 4. Port hygiene (final check)

```
kill 21113 → lsof -nP -iTCP:8094 -sTCP:LISTEN → (empty, exit 1)
             lsof -nP -iTCP:8194 -sTCP:LISTEN → (empty, exit 1)
             curl http://127.0.0.1:8094/dashboard/login → http8094=000 (refused)
```
**No stray processes on 8094/8194.**

## 5. Tests (unit gate for changed code)

Changed code: `frontend/tests/payment-uat.e2e.ts` (new test file only; no production code touched).

**Command:**
```
cd frontend && /Users/xpop/.bun/bin/bun x e2e run tests/payment-uat.e2e.ts
```
**Exit code: 0**
```
 Test Files  1 passed (1)
      Tests  4 passed (4)
E2E_EXIT=0
```

**Commit:** none required by this card (evidence-only + new test file; lead decides whether to fold `frontend/tests/payment-uat.e2e.ts` + this evidence file into the next repo commit).
