# [E2E] Prove e2e MCP + mimo agent loop on the dashboard — QA evidence

Date: 2026-12-10 16:28 +07 · Executor: xpay-qa (task 01a25f3c-bb39-73b1-8025-bc176a82ab8f)

## STATUS

DONE — all 4 acceptance criteria proven with commands, exit codes and ids.

## Acceptance criteria → evidence

### AC 1 — Drive the app through the e2e skill + e2e-xpay MCP

- Skill read first: `frontend/.agents/skills/e2e/SKILL.md` (per instruction).
- MCP `open_session` (server `e2e-xpay`, no args → picks up `frontend/e2e.config.ts`):
  - **session id: `01a25f46-5f79-71d4-bed5-7d680f0f1c4e`**, target `web` (engine web 0.17.2), headless
  - Hub app auto-started via `bash scripts/e2e-hub.sh` → ready at `http://127.0.0.1:8094/` (log `frontend/.e2e/logs/app.log`)
  - Opened on `/dashboard/login` — real dashboard served by the paymux hub
- Inspect: `call {tool:"observe"}` → revision b4→b8, 14 nodes, sees "Sign in to xPay" heading, Email/Password fields, Continue button.
- `close_session` → "Session 01a25f46-… closed (closed by the agent); 4 tool calls ran."

### AC 2 — At least one passing assertion

- **Locator assertions (MCP session, run_code):** test lines recorded by the session:
  1. `await expect(screen.getByRole('heading', { name: 'Sign in to xPay' })).toBeVisible();`
  2. `await expect(screen.getByRole('button', { name: 'Continue' })).toBeEnabled();`
  3. `await expect(screen.getByLabel('Email address')).toBeVisible();`
  - Returned: `{"title":"Sign in - xPay","headingVisible":true,"buttonEnabled":true,"emailVisible":true}`, url `http://127.0.0.1:8094/dashboard/login`
- **Agent assertion (CLI run, mimo loop):** `agent.assert "the screen shows a web application (dashboard, login, or setup UI) — re…" 7.04s · 2 model calls` ✓

### AC 3 — Exact commands, exit codes, ids

| # | Command (cwd noted) | Exit / id |
| --- | --- | --- |
| 1 | `mcp_e2e_xpay open_session` (frontend config) | session `01a25f46-5f79-71d4-bed5-7d680f0f1c4e` |
| 2 | `mcp call observe` / `call run_code` (3 locator expects) | passed, session test lines 1–3 |
| 3 | `cd frontend && PATH=/Users/xpop/.bun/bin:$PATH bun x e2e run tests/agent-smoke.e2e.ts` | **E2E_EXIT=0**, run id **`01a25f47-f930-7d57-bbfa-656d64635adb`** |
| 4 | `mcp close_session 01a25f46-…` | closed, 4 tool calls |
| 5 | `lsof -nP -iTCP:8094 -sTCP:LISTEN` / `:8194` | exit 1 each → no listener (clean) |

CLI run output (verbatim tail):

```
 RUN  e2e v0.26.1 /Volumes/M2_1TB/xdev/xPay/frontend
      run 01a25f47-f930-7d57-bbfa-656d64635adb · targets: web
      model xi.chat/mimo-v2.6-flash
 ✓ target "web" command at http://127.0.0.1:8094/ reused 21ms
   ✓ agent smoke: mimo can read the dashboard screen > agent.assert "the screen shows a web application …" 7.04s · 2 model calls
   ✓ |web| tests/agent-smoke.e2e.ts (1 test) 9.10s ai 1.0k tokens · 83% cached
 Test Files  1 passed (1)
      Tests  1 passed (1)
         AI  1.0k tokens · 83% cached · 2 model calls · xi.chat/mimo-v2.6-flash
E2E_EXIT=0
```

Notes: first CLI attempt failed with `sh: bun: command not found` (exit 127) — fixed by prepending `/Users/xpop/.bun/bin` to PATH (same fix as `frontend/scripts/e2e-mcp.mjs` wrapper). AI SDK warnings about `responseFormat` are non-fatal (mimo lacks structuredOutputs; e2e falls back per config comment).

### AC 4 — No stray processes

- `close_session` done (above).
- `lsof -nP -iTCP:8094 -sTCP:LISTEN` → exit 1 (nothing listening); `:8194` → exit 1. No stray processes on either port.

## Tests (for the completion gate)

- Command: `cd /Volumes/M2_1TB/xdev/xPay/frontend && export PATH="/Users/xpop/.bun/bin:$PATH" && bun x e2e run tests/agent-smoke.e2e.ts`
- Output (exit 0):

```
 Test Files  1 passed (1)
      Tests  1 passed (1)
         AI  1.0k tokens · 83% cached · 2 model calls · xi.chat/mimo-v2.6-flash
E2E_EXIT=0
```

- Prior regression: `cargo test --workspace` on the auth/MFA worktrees passed 51/0 and 59/0 earlier today (see 03-01-qa-review-evidence.md, 03-01-mfa-qa-review-evidence.md) — not re-run for this frontend-only proof card.

## Changed files

- none (proof card — no code written; evidence file `e2e-mcp-proof-evidence.md` is this document)

## Commit

- none (no code diff from this task; e2e wiring itself is uncommitted per `e2e-install-evidence.md` — owner/lead decides branch + commit)

## Remaining risk

- Model provider warnings (`responseFormat` unsupported) are cosmetic; agent loop proved working (2 model calls, assertion passed).
- Hub data/seed reused across runs (`reuseExisting`) — fine for smoke, stateful flows would need fixtures.
