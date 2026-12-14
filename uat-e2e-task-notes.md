# Task #11 progress notes — Payment e2e → UAT-ready for 10 users

## Repo layout (workspace /Volumes/M2_1TB/xdev/xPay)
- Go hub: `cmd/xpay` (serve, migrate, user create, app create, fx set), `cmd/xpay-e2eseed` (seeds payments/ledger rows for Playwright e2e), `cmd/xpay-home`.
- Frontend (dashboard + home) under `frontend/` — React + Vite, Playwright configs:
  - `frontend/playwright.dashboard.config.ts` (testDir `dashboard/e2e`, port 8093 default via `XPAY_E2E_PORT`, globalSetup builds+seeds+serves hub on throwaway tmp dir, then kills+removes).
  - `frontend/playwright.home.config.ts` (public home page).
- Agentic e2e framework: `frontend/e2e.config.ts` — single target web engine, app url `http://127.0.0.1:8094`, app.command = `bash scripts/e2e-hub.sh` (reuseExisting), model = xi/mimo via `frontend/.env.local` (MIMO key). CLI: `bun x e2e run` from `frontend/`. MCP server `e2e-xpay` via `frontend/scripts/e2e-mcp.mjs` → `node_modules/e2e/dist/cli/bin.js mcp`.
- Hub script `frontend/scripts/e2e-hub.sh`: persistent data dir `frontend/.e2e/hub-data`, binary `frontend/.e2e/hub-bin/xpay`, port 8094 (+100 = 8194 internal), dev mode, 2FA skipped, seeds ONE owner `owner@example.com` / `correct horse battery` (admin role), app "Demo", FX USD. XPAY_* env scrubbed from parent env — only its own exports apply.
- Existing e2e tests (agentic): `frontend/tests/agent-smoke.e2e.ts` (agent.assert on /), `frontend/tests/example.e2e.ts` (locator).
- Playwright dashboard specs (14): payment-timeline, risk-review, oauth-consent, workspace, tabs, themes, peek, phone, idle, reauth, default-currency, etc. `payment-timeline.spec.ts` drives `/dashboard/payments/pay_e2e_tries` etc. — seeded payment rows exist only in Playwright global-setup's `xpay-e2eseed` seed (tmp dir), NOT in the persistent 8094 hub data dir (e2e-hub.sh seeds only owner/app/fx).
- `scripts/e2e-full.sh`: heavy full-suite (docker postgres, both repos, playwright home+dashboard, smoke.sh, promptpay go tests). Too heavy for this card; reference only.
- examples/: deposit-withdraw-sandbox (Go), promptpay-checkout, webhook-receiver, etc. — SDK examples, not dashboard flows.

## Key implication
- The persistent UAT hub at :8094 has NO seeded payments (no e2eseed). Payment flows visible in dashboard = whatever CLI/API can create: need to check `cmd/xpay` subcommands (payment create? charge?) and hub HTTP API. PromptPay/transfer likely Go-level tests (`TestPromptPayEndToEnd` in pkg/hub).
- For "payment-flow e2e against running hub :8094": may need to (a) create payment via CLI/API into the 8094 data dir, then (b) assert in dashboard via e2e test/MCP; or run Playwright `test:dashboard` (has full seed incl. payments) as the payment scenarios + agentic checks on 8094.
- UAT users: `xpay user create --email ... --role ??? --password-stdin` — need to check available roles (admin vs member?) and whether non-admin users can log into /dashboard. Verify login per account (scripted: curl login POST or e2e).
- Hard constraint: sandbox only; hub runs XPAY_ENV=development with throwaway SQLite — safe.

## Still to learn
1. `cmd/xpay` subcommands: user create flags/roles, any payment/charge/transfer commands, API endpoints for payments.
2. Dashboard login flow (POST /dashboard/login?) for scripted credential check.
3. What the dashboard shows for payments list (route /dashboard/payments) — needs seeded payment rows? Does e2eseed work against the 8094 persistent DB (can I run `xpay-e2eseed` with XPAY_DATA_DIR set)? It's built from cmd/xpay-e2eseed; global-setup runs it with hubEnv. Check hub-env.ts + e2eseed main to see if it can seed the persistent hub DB.
4. Whether non-admin role can login to dashboard (role matrix).
