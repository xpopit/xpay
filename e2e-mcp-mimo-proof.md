# [E2E] Proof — e2e MCP + mimo agent loop on the dashboard

- **Date:** 2026-12-10
- **Card:** task #10 (01a25f3c-bb39-73b1-8025-bc176a82ab8f) — proof for the e2e <-> goclaw binding (ref: `frontend/e2e-install-evidence.md`)
- **Skill:** `e2e` (read `frontend/.agents/skills/e2e/SKILL.md` first — done)
- **Config:** `frontend/e2e.config.ts` — engine `@e2e-dev/web`, model `xi.chat/mimo-v2.6-flash` (key from `frontend/.env.local`), app command `bash scripts/e2e-hub.sh` → `http://127.0.0.1:8094`, `reuseExisting: true`
- **App under test:** xpay hub with the dashboard embedded, started automatically by the skill/app command (hub was already serving on 8094 and was reused)

## Acceptance criteria → evidence

### AC1 — Drive the app through the e2e skill (MCP session open → inspect → close)

- Skill read: `frontend/.agents/skills/e2e/SKILL.md` (loaded before acting).
- MCP `open_session` → **session id `01a25f3d-ae48-7807-a6e0-180065ff2515`** (target `web`, engine `web 0.17.2`, headless, config `frontend/e2e.config.ts`).
- Inspect: `observe` → screen `/dashboard/login`, 14 nodes (Sign in to xPay, Email address, Password, Continue).
- Drive: `run_code` filled `owner@example.com` / `correct horse battery`, clicked Continue → app navigated.
- Result line (verbatim from MCP): `5. await browser.url(); -> "http://127.0.0.1:8094/dashboard/overview"` — login succeeded, dashboard overview loaded (280 nodes, Revenue + Payment outcomes regions).
- `close_session` → `Session 01a25f3d-ae48-7807-a6e0-180065ff2515 closed (closed by the agent); 6 tool calls ran.`

### AC2 — At least one passing assertion (locator or agent.assert)

**A. Live MCP locator assertions (session 01a25f3d-ae48-7807-a6e0-180065ff2515):** final `run_code` returned

```json
{"headingVisible":true,"paymentsLinkVisible":true,"revenueGrossVisible":true,"assertions":4}
```

Test lines printed by the session (verbatim):

```
1. await expect(screen.getByRole('heading', { name: 'Overview', exact: true })).toBeVisible();
2. await expect(screen.getByRole('link', { name: 'Payments', exact: true })).toBeVisible();
3. await expect(screen.getByRole('region', { name: 'Revenue' }).getByText('Gross', { exact: true }).first()).toBeVisible();
4. await expect(screen.getByRole('region', { name: 'Revenue' }).getByText('$0.00').first()).toBeVisible();
5. await browser.url(); -> "http://127.0.0.1:8094/dashboard/overview"
```

All 4 locator assertions passed (no failure raised).

**B. CLI run with the mimo agent loop (the proof card's main line):**

Command (run from `frontend/`):

```
/Users/xpop/.bun/bin/bun x e2e run tests/agent-smoke.e2e.ts
```

Verbatim output:

```
 RUN  e2e v0.26.1 /Volumes/M2_1TB/xdev/xPay/frontend
      run 01a25f3f-bc4e-7b1d-950b-5e53de22b586 · targets: web
      model xi.chat/mimo-v2.6-flash
 ℹ target "web" command: reusing the process already serving http://127.0.0.1:8094/
  ✓ target "web" command at http://127.0.0.1:8094/ reused 19ms
   ✓ agent smoke: mimo can read the dashboard screen > agent.assert "the screen shows a web application (dashboard, login, or setup UI) — re…" 5.25s · 1 model call
   ✓ |web| tests/agent-smoke.e2e.ts (1 test) 6.92s ai 858 tokens · 95% cached
 Test Files  1 passed (1)
      Tests  1 passed (1)
         AI  858 tokens · 95% cached · 1 model calls · xi.chat/mimo-v2.6-flash
   Duration  7.22s (startup 19ms)
E2E_EXIT=0
```

- **Test file id:** `tests/agent-smoke.e2e.ts` (test: `agent smoke: mimo can read the dashboard screen`)
- **Run id:** `01a25f3f-bc4e-7b1d-950b-5e53de22b586`
- **Model:** `xi.chat/mimo-v2.6-flash` — 1 model call, `agent.assert` PASSED in 5.25s
- **Exit code:** 0 (`Tests 1 passed (1)`)

### AC3 — Exact commands, exit codes, ids

| # | Command | Exit | Key output |
| - | ------- | ---- | ---------- |
| 1 | MCP `open_session` | 0 | session `01a25f3d-ae48-7807-a6e0-180065ff2515`, target web, hub reused at `http://127.0.0.1:8094/` |
| 2 | MCP `observe` | 0 | screen `/dashboard/login`, 14 nodes |
| 3 | MCP `run_code` (login fill + click) | 0 | `browser.url() -> "http://127.0.0.1:8094/dashboard/overview"` |
| 4 | MCP `run_code` (4 locator assertions) | 0 | `{"headingVisible":true,"paymentsLinkVisible":true,"revenueGrossVisible":true,"assertions":4}` |
| 5 | `bun x e2e run tests/agent-smoke.e2e.ts` (cwd `frontend/`) | **0** | `Tests 1 passed (1)`, run id `01a25f3f-bc4e-7b1d-950b-5e53de22b586`, model `xi.chat/mimo-v2.6-flash`, `agent.assert ... 5.25s · 1 model call` |
| 6 | MCP `close_session` | 0 | `closed (closed by the agent); 6 tool calls ran` |
| 7 | `lsof -nP -iTCP:8094 -sTCP:LISTEN` / `:8194` | 1 / 1 | no listeners on either port after close (exit 1 = no match) |
| 8 | `curl --max-time 3 http://127.0.0.1:8094/` | — | `8094_HTTP=000` (connection refused — app command stopped with the session) |

### AC4 — close_session + no stray processes

- Session `01a25f3d-ae48-7807-a6e0-180065ff2515` closed explicitly via `close_session` (only session opened; none left open).
- After close: no process listening on **8094** (lsof exit 1) and none on **8194** (lsof exit 1); HTTP probe refused (`000`). No stray processes.

## Commands summary (verbatim)

```
# 1) MCP session (via e2e-xpay server, skill-approved)
open_session → 01a25f3d-ae48-7807-a6e0-180065ff2515
observe / run_code (login) / run_code (4 assertions) / close_session

# 2) CLI agent-loop proof
cd /Volumes/M2_1TB/xdev/xPay/frontend
/Users/xpop/.bun/bin/bun x e2e run tests/agent-smoke.e2e.ts    # exit 0, 1 passed

# 3) port hygiene after close
lsof -nP -iTCP:8094 -sTCP:LISTEN   # exit 1 (no listener)
lsof -nP -iTCP:8194 -sTCP:LISTEN   # exit 1 (no listener)
```

Note: plain `bun` is not on this shell's PATH (`sh: bun: command not found`) — the absolute path `/Users/xpop/.bun/bin/bun` (same binary `scripts/e2e-hub.sh` resolves) was used.

## Gaps / notes

- Two intermediate `run_code` attempts failed and were corrected (not hidden): `screen.locator is not a function` (API misuse — `screen` exposes `getBy*`, not `.locator`) and `LOCATOR_AMBIGUOUS` on broad `getByText("$0.00")` (93 matches) / region-scoped `Gross` (3 matches — chart legend) — fixed with `exact: true` + `.first()` scoped to the Revenue region. Final run: 4/4 passed.
- Hub dashboard login uses the seeded `owner@example.com` account from `scripts/e2e-hub.sh` (dev seed, password in that script — dev-only fixture).
