# UAT Payment E2E Evidence — Task #12 (follow-up to 01a25f69)

**Date:** 2026-12-10 (Asia/Bangkok) · **Mode:** sandbox/dev only — hub runs `PAYMUX_ENV=development`, throwaway SQLite at `frontend/.e2e/hub-data/`, 2FA skipped (`PAYMUX_DEV_SKIP_2FA=true`). No real money, no production payment providers touched (repo hard constraint).

## 1. Payment-flow e2e (framework: e2e skill, `bun x e2e run` from `frontend/`)

Test file: `frontend/tests/payment-uat.e2e.ts` (exists from parent card; sign-in session setup + 3 payment flow checks) against the live hub started by `scripts/e2e-hub.sh` on `http://127.0.0.1:8094`.

**Command:**
```
cd frontend && export PATH="/Users/xpop/.bun/bin:$PATH" && bun x e2e run tests/payment-uat.e2e.ts
```
**Run id:** `01a25f8d-08c7-7b2b-80fa-14af75ed7ad2` · **Exit code: 0** · model `xi.chat/mimo-v2.6-flash` · target reused the already-running hub (`reusing the process already serving http://127.0.0.1:8094/`).

**Verbatim output:**
```
 RUN  e2e v0.26.1 /Volumes/M2_1TB/xdev/xPay/frontend
      run 01a25f8d-08c7-7b2b-80fa-14af75ed7ad2 · targets: web
      model xi.chat/mimo-v2.6-flash
ℹ target "web" command: reusing the process already serving http://127.0.0.1:8094/
 ✓ target "web" command at http://127.0.0.1:8094/ reused 58ms
   ✓ |web| tests/payment-uat.e2e.ts > sign in as the UAT owner 2.71s
   ✓ |web| tests/payment-uat.e2e.ts > uat-payment > owner lands on the dashboard overview 272ms
   ✓ |web| tests/payment-uat.e2e.ts > uat-payment > seeded payment timeline renders its failure detail 306ms
   ✓ uat-payment > payments list shows seeded payments > agent.assert "the payments list page shows a table or list of payments with amounts —…" 3.90s · 1 model call
 ✓ |web| tests/payment-uat.e2e.ts (4 tests) 7.39s ai 9.8k tokens · 100% cached
 Test Files  1 passed (1)
      Tests  4 passed (4)
   Start at  17:43:28
   Duration  7.78s (startup 58ms)
E2E_EXIT=0
```

### Per-test pass/fail table

| # | Test / flow | Check | Result |
|---|-------------|-------|--------|
| 1 | Sign-in setup (`test.setup`, session `uat`) | owner login form → lands on `/dashboard/(overview)?`, session saved | **PASS** (2.71s) |
| 2 | Dashboard overview | `/dashboard/overview` heading visible | **PASS** (272ms) |
| 3 | Payment detail timeline | `/dashboard/payments/pay_e2e_tries` → `.payment-timeline` visible + contains `insufficient funds` (locator assertions) | **PASS** (306ms) |
| 4 | Payments list | `/dashboard/payments` → `agent.assert`: table/list of payments with amounts | **PASS** (3.90s, 1 model call) |
| — | Deposit/withdraw (`examples/deposit-withdraw-sandbox`) | standalone Go demo app, not a hub flow | **NOT RUN** — no hub UI surface; covered by `go test ./examples/deposit-withdraw-sandbox/` separately |
| — | Transfer / PromptPay | Go-level test only (`go test ./pkg/hub -run TestPromptPayEndToEnd`), no dashboard UI | **NOT RUN** — nothing to drive via the e2e framework on :8094 |
| — | Real provider charge (Stripe/PayU/Razorpay/…) | needs live provider sandbox credentials | **NOT RUN** — no provider sandbox wired; hard constraint forbids touching real money |

Prior run (parent card): `01a25f86-0f5a-7ba1-a732-ef7eac898e10`, exit 0, 4/4 — this follow-up re-run reproduces it.

## 2. Unit tests covering changed code

**Command 1 (Go package tests incl. `pkg/hub/looseperms_test.go` from the workspace diff):**
```
go test ./pkg/...
```
(run from repo root `/Volumes/M2_1TB/xdev/xPay`)
**Exit code: 0**
```
ok  	github.com/velixio/paymux/pkg/bincountry	(cached)
?   	github.com/velixio/paymux/pkg/bincountry/gen	[no test files]
ok  	github.com/velixio/paymux/pkg/connector	(cached)
ok  	github.com/velixio/paymux/pkg/connector/connectortest	(cached)
ok  	github.com/velixio/paymux/pkg/connector/money	(cached)
GO_EXIT=0
```
(all `ok`, no `FAIL` lines; full run exit 0)

**Command 2 (frontend unit suite):**
```
cd frontend && bun run test:frontend
```
**Exit code: 0**
```
 Test Files  44 passed (44)
      Tests  438 passed (438)
   Duration  6.80s
```

## 3. UAT users — 10 accounts verified

**DB count (sqlite3 against the UAT data dir):**
```
sqlite3 frontend/.e2e/hub-data/paymux.db "SELECT count(*) FROM users; SELECT email FROM users ORDER BY email;"
```
**Exit code: 0** → `11` rows: `owner@example.com` + `uat01@uat.xpay.test` … `uat10@uat.xpay.test` (all 10 listed verbatim in the run).

**Scripted login check** (GET login → extract CSRF → POST credentials → follow redirect to `/dashboard/`):
```
TOTAL pass=10 fail=0
uat01..uat10: PASS (http://127.0.0.1:8094/dashboard/overview)   ← each line identical shape
```

### 10-account table (credentials: UAT-only throwaway, recorded HERE ONLY — never commit to git, never reuse real user credentials)

| Account | Password | Role | DB row | Login |
|---------|----------|------|--------|-------|
| uat01@uat.xpay.test | uat-pay-2026-01 | operator | ✓ | PASS → /dashboard/overview |
| uat02@uat.xpay.test | uat-pay-2026-02 | operator | ✓ | PASS → /dashboard/overview |
| uat03@uat.xpay.test | uat-pay-2026-03 | operator | ✓ | PASS → /dashboard/overview |
| uat04@uat.xpay.test | uat-pay-2026-04 | operator | ✓ | PASS → /dashboard/overview |
| uat05@uat.xpay.test | uat-pay-2026-05 | operator | ✓ | PASS → /dashboard/overview |
| uat06@uat.xpay.test | uat-pay-2026-06 | operator | ✓ | PASS → /dashboard/overview |
| uat07@uat.xpay.test | uat-pay-2026-07 | operator | ✓ | PASS → /dashboard/overview |
| uat08@uat.xpay.test | uat-pay-2026-08 | operator | ✓ | PASS → /dashboard/overview |
| uat09@uat.xpay.test | uat-pay-2026-09 | operator | ✓ | PASS → /dashboard/overview |
| uat10@uat.xpay.test | uat-pay-2026-10 | operator | ✓ | PASS → /dashboard/overview |

Provisioning (parent card, exit 0 each): `printf '<pw>\n' | ./frontend/.e2e/hub-bin/paymux user create --email uatNN@uat.xpay.test --role operator --password-stdin` with `PAYMUX_DATA_DIR=frontend/.e2e/hub-data`. Admin account: `owner@example.com` / dev seed fixture `correct horse battery`. In production-like UAT each user gets a one-time enrolment code out-of-band (dev mode skips 2FA).

## 4. UAT handoff notes

- **Start the UAT environment:**
  ```
  cd frontend && bash scripts/e2e-hub.sh
  ```
  Builds hub + dashboard (cached), seeds once (owner/Demo/FX), serves at **http://127.0.0.1:8094** (internal diagnostics :8194). First run creates data at `frontend/.e2e/hub-data/` (SQLite; master key `frontend/.e2e/hub-data/master.key` — keep private, mode 600).
- **Accounts live in:** `frontend/.e2e/hub-data/paymux.db` → `users` table (11 rows). Credentials table above.
- **Run the payment e2e:** `cd frontend && export PATH="/Users/xpop/.bun/bin:$PATH" && bun x e2e run tests/payment-uat.e2e.ts` (hub must be up; `reuseExisting: true` in `frontend/e2e.config.ts` reuses it).
- **Flows NOT RUN (honest):** deposit/withdraw sandbox demo (standalone Go example, not hub UI); transfer/PromptPay (Go-level test only); real provider charges (no sandbox credentials wired — hard constraint: sandbox/test mode only).
- **Environment caveats:** dev mode = 2FA skipped + seeded dev fixture password; brute-force limiter active (don't hammer failed logins from one IP).

## 5. Port hygiene (final)

After verification the hub is stopped; checked with:
```
lsof -nP -iTCP:8094 -sTCP:LISTEN   → empty (exit 1)
lsof -nP -iTCP:8194 -sTCP:LISTEN   → empty (exit 1)
curl --max-time 2 http://127.0.0.1:8094/dashboard/login → 000 (refused)
```
No e2e MCP session was opened in this follow-up (CLI runs only); no stray processes left on 8094/8194.
