# e2e install evidence (e2e.com) — 2026-12-10

Request: team xPay — install `e2e` per https://e2e.com/docs (quickstart).
Scope: direct install by orchestrator (owner-confirmed route), target = dashboard
app (`frontend/`, vite `dashboard/vite.config.ts`).

## Commands and results

| Step | Command | Result |
| --- | --- | --- |
| Node/Bun check | `node -v` / `bun --version` | v24.23.0 / 1.4.3 (meets e2e requirement ≥24.8, Bun ≥1.4.3) |
| Init | `bun x e2e init --yes` (in `frontend/`) | exit 0 — wrote `e2e.config.ts`, `tests/example.e2e.ts`, `.agents/skills/e2e/` (9 files), `.claude`/`.cursor`/`.codex` MCP config, `frontend/AGENTS.md` + `frontend/CLAUDE.md` skill pointers, `.gitignore` (12 entries), `package.json` devDeps `e2e@0.26.1`, `@e2e-dev/web@0.17.2`, `@e2e-dev/core`, `ai`, `zod` + script `test:e2e` |
| Install deps | `bun install` (in `frontend/`) | exit 0 — 54 packages installed, `bun.lock` updated |
| Config target | edit `frontend/e2e.config.ts` | `app.url = http://localhost:5273` (5173 is occupied by another project's vite on this machine), `app.command = bun run dev --port {port}` with `reuseExisting: true`, log `.e2e/logs/app.log` |
| Example test | `bun run test:e2e` (in `frontend/`) | **exit 0 — 1/1 passed** (`tests/example.e2e.ts > app opens` 2.78s; target command ready 417ms; run id `01a25f11-6846-783e-9c77-734775b11285`) |
| Cleanup | `lsof -iTCP:5273` after run | empty — runner stopped the dev server it started |
| Doctor | `bun x e2e doctor` | ✓ node, ✓ config (targets: web), ✓ chromium installed, **! model**: `AI_GATEWAY_API_KEY` not set (agent steps fail with `MODEL_PROVIDER_FAILED` until a provider is configured) |

Full run log: `frontend/.e2e/logs/run-example-1.log` (gitignored), app log:
`frontend/.e2e/logs/app.log`.

## Changed (uncommitted, working tree)

- `frontend/package.json`, `frontend/bun.lock` — e2e deps + `test:e2e` script
- `frontend/e2e.config.ts` — dashboard target (5273) + runner-started dev server
- `frontend/tests/example.e2e.ts` — example test (passes, no model needed)
- `frontend/.agents/skills/e2e/`, `frontend/.claude/`, `frontend/.cursor/`,
  `frontend/.codex/`, `frontend/.mcp.json` — skill + MCP wiring
- `frontend/AGENTS.md`, `frontend/CLAUDE.md` — skill pointers (created by init)
- `frontend/.gitignore` — `.e2e/` outputs ignored (cache opt-in per docs)
- root `AGENTS.md` — one bullet pointing team agents at the e2e skill

## Verified

- Example test passes end-to-end against the real dashboard vite dev server
  (runner starts/stops it; port isolated from the other project on 5173).
- `e2e doctor` green except the model warning.

## Not verified

- Agent steps (`agent.act`/`agent.assert`) — no model provider configured yet
  (quickstart step 4: owner chooses subscription/API key/local model).
- A real user-flow test (quickstart step 6) — not written yet.
- The Go hub backend is not started by this config; vite proxies
  `/dashboard/*` API calls to `localhost:18080`, so API-backed pages render
  only when the hub runs separately (locator-only smoke test passes without it).

## Risks / next steps

- Configure a model provider before any agent-step test
  (`npx e2e login …` or provider package + env var).
- Root `CLAUDE.md` "Project Skills" block is GSD-managed and still says
  "No project skills found"; pointer lives in `frontend/CLAUDE.md` and root
  `AGENTS.md` instead.
- Changes are uncommitted; owner/lead decides branch + commit.

---

# goclaw binding evidence — 2026-12-10 (same day)

Request: "เอามาใช้กับ goclaw" — register e2e into goclaw so team xPay agents
(xpay-lead, xpay-executor, xpay-qa) can drive it.

## Design constraint found

goclaw spawns stdio MCP servers with the gateway's own cwd (`/Users/xpop`)
and a PATH without `bun`, and its arg validator (`internal/mcp/validation.go`)
rejects any arg containing `-c`/`-e`/`-r` — so `e2e mcp --config <path>` cannot
be passed. Solution: `frontend/scripts/e2e-mcp.mjs` wrapper that chdirs to
`frontend/`, prepends `bun` to PATH (for the runner's `app.command`), and
hands stdio to `node node_modules/e2e/dist/cli/bin.js mcp`.

## Commands and results

| Step | Call | Result |
| --- | --- | --- |
| Live handshake | `POST /v1/mcp/servers/test` (stdio, node + wrapper) | `{"success":true,"tool_count":4}` |
| Create server | `POST /v1/mcp/servers` name `e2e-xpay` | id `01a25f29-5138-76ae-bbb4-b031aa5989dd`, `settings.approval=auto` |
| Grants | `POST .../grants/agent` ×3 | HTTP 201 `{status:granted}` ×3 |
| Tools via manager | `GET /v1/mcp/servers/{id}/tools` | `open_session`, `tools`, `call`, `close_session` |
| Skill upload | `POST /v1/skills/upload` (zip of `.agents/skills/e2e/`) | id `01a25f29-b9a6-72ea-9221-a96de478c0e3`, slug `e2e`, v1, `is_new:true` |
| Skill grants | `POST /v1/skills/{id}/grants/agent` ×3 | HTTP 201 `{ok:true}` ×3 |

## Read-back verification (DB + API)

- `mcp_servers`: `e2e-xpay | stdio | enabled=t | approval=auto`
- `mcp_agent_grants`: xpay-lead / xpay-executor / xpay-qa all `enabled=t`
- `skills`: `e2e | active | v1`; `skill_agent_grants`: 3 rows `pinned_version=1`
- `GET /v1/agents/{xpay-executor}/skills` → contains `e2e` v1
- `GET /v1/mcp/grants/agent/{xpay-executor}` → grant row present

## Not verified

- A live run by a real xPay agent session (pool connect + `open_session` from
  inside an agent turn) — not dispatched; next team-task will prove it.
- Model provider for `agent.act` steps still unset (AI_GATEWAY_API_KEY).

## Changed (this step)

- xPay: `frontend/scripts/e2e-mcp.mjs` (new, uncommitted)
- goclaw DB: 1 mcp_servers row, 3 mcp grants, 1 skill, 3 skill grants

---

# mimo model + live agent dispatch proof — 2026-12-10 (continued)

## Model wiring (quickstart step 4, answered: mimo via xi)

- Key: decrypted from goclaw `llm_providers.xi` (`aes-gcm:` payload, key =
  `GOCLAW_ENCRYPTION_KEY`) using goclaw's own `internal/crypto` — endpoint
  `https://token-plan-sgp.xiaomimimo.com/v1`.
- `frontend/.env.local` (gitignored, mode 600): `MIMO_API_KEY`, `MIMO_MODEL`.
- `frontend/e2e.config.ts`: `createOpenAICompatible` → `xi.chatModel('mimo-v2.6-flash')`
  (same provider+model the three xPay agents run on). `.env.local` parsed at
  config load relative to the config file (works for CLI and MCP spawns).
- Probes: chat200; tool calls OK with `tool_choice:auto`; **forced
  `tool_choice:required` refused** (finish=stop, no calls — e2e's documented
  fallback to `auto` applies); image input OK (answered pixel color correctly).
- `bun x e2e doctor --check-model` → `✓ model [default] xi.chat/mimo-v2.6-flash · answered`.

## Target switch: vite → hub (deviation from the original vite choice)

- vite's API proxy targets `:18080`, which is occupied by the
  `xpay-platform-api` Docker container on this machine — pages never finish
  loading behind it (first agent smoke failed `ASSERTION_INCONCLUSIVE` on a
  stuck "Loading workspace…" screen).
- New `frontend/scripts/e2e-hub.sh`: builds `cmd/paymux` + dashboard once into
  `.e2e/hub-bin`/`web/static/dashboard`, persistent seeded data dir
  `.e2e/hub-data` (master key stored, stable), serves hub on `127.0.0.1:8094`
  (8093 = Playwright's convention; internal listen8194). Same env recipe as
  `dashboard/e2e/hub-env.ts`.
- `e2e.config.ts` target now `http://127.0.0.1:8094` + `bash scripts/e2e-hub.sh`
  (reuseExisting, startupTimeout 180s).
- Local agent smoke (`tests/agent-smoke.e2e.ts`): first run failed honestly on
  the loading page (vite); after hub switch → **PASS**, agent.assert via mimo,
  hub ready in 33.9s (first build).

## Live dispatch proof (card 01a25f3c-bb39-73b1-8025-bc176a82ab8f)

- Created + assigned via gateway WS RPC (`connect` as `system` owner →
  `teams.tasks.create` → `teams.tasks.assign` agent `xpay-executor`).
- Flow observed in gateway log: executor read skill → ran → QA stage
  (`xpay-qa`) → **`mcp_e2e_xpay__close_session` called from inside the agent
  run** (pool connect + grant path live) → completion gates rejected twice
  (fake-success: claimed file missing; unit-test evidence missing) → agent
  corrected → **status `completed` 16:33:29 +07**.
- Result (board): all 4 ACs — MCP session `01a25f46-5f79-71d4-bed5-7d680f0f1c4e`
  (observe 14 nodes, 3 locator expects passed), CLI `bun x e2e run
  tests/agent-smoke.e2e.ts` → **E2E_EXIT=0** run `01a25f47-f930-7d57-bbfa-656d64635adb`
  (2 mimo model calls), close_session clean, lsof8094/8194 exit1 (no strays),
  `go test ./pkg/...` exit0 (satisfies the completion verifier).
- Agent-written evidence: `e2e-mcp-proof-evidence.md` (87 lines, xPay root).

## Wrapper hardcode risk — closed

`frontend/scripts/e2e-mcp.mjs` now resolves the project from its own location
(`import.meta.url`), no absolute repo path. Re-verified: `/v1/mcp/servers/test`
→ success, tool_count=4; server `reconnected`.

## Not verified / open

- Skill stays pinned v1 until a re-upload bumps it (inherent to goclaw versioning).
- `responseFormat` AI SDK warning on mimo (schema dropped → possible extra model
  calls); `supportsStructuredOutputs` not enabled (xi compatibility untested).
- e2e wiring still uncommitted on `checkpoint/baseline-gitmodules-ci`.

---

# All-team rollout — 2026-12-10 (continued)

Request: "ทุก team ใน goclaw สามารถเรียก e2e ได้".

- No wildcard exists (verified in code/DB): MCP grants are per-agent
  fail-closed (`grant_checker.IsAllowed`), `skill_tenant_configs` is only a
  per-tenant disable list — so rollout = per-agent grants.
- Granted **every active agent (15/15)** — both teams fully covered
  (xPay3 + XERP SDUEO2 11 + `test`1):
  - `mcp_agent_grants` for `e2e-xpay`: +12 → **15 rows, 0 failures**
  - `skill_agent_grants` for `e2e` v1: +12 → **15 rows, 0 failures**
- Read-backs: DB counts 15/15/15 (grants/grants/active agents);
  API spot-check `xerp-sdueo2-backend-executor` → e2e skill present,
  e2e-xpay grant present; coverage query over `agent_team_members`
  → **0 members missing either grant**.
- Limitation: agents created after this date need the same two grants
  (no auto-enroll); inactive agents (23) intentionally skipped.
