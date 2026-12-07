<!-- GSD:project-start source:PROJECT.md -->

## Project

**ZCode + GSD Token-Efficient Persistent Memory**

An initiative to extend the existing ZCode + GSD development workflow so that total token
consumption drops measurably without losing project knowledge, requirements, owner
decisions, business invariants, task progress, or QA evidence. It is a meta-project
(tooling + workflow + memory layer) executed inside the xPay workspace, for the owner
running ZCode as the primary coding runtime.

**Core Value:** Token savings must never cost correctness: no lost requirements, no lost owner decisions,
no skipped QA gates, no stale memory treated as verified truth — and every claim backed
by evidence.

### Constraints

- **Runtime**: ZCode only (app 4.1.2 / CLI 0.18.3) — no GoClaw, no new orchestrator.
- **Workflow**: GSD is the sole project-state manager; `.planning/` artifacts canonical, `.memory/` supplemental — load per `.memory/context-policy.yaml` task classes; only VERIFIED memory records are established fact (CANDIDATE/STALE/SUPERSEDED/INVALIDATED never treated as truth).
- **Correctness**: Never sacrifice correctness for token savings; never claim success without evidence (owner hard constraints).
- **Security**: Never persist credentials/API keys/tokens in memory; preserve security warnings verbatim.
- **Execution policy**: AUDIT → PLAN → IMPLEMENT → UNIT TEST → INTEGRATION TEST → MEMORY TEST → TOKEN BENCHMARK → VERIFY; FAIL → STOP → ROOT CAUSE → FIX → RERUN.
- **Sequencing**: Owner chose Standard granularity, **Parallel plan execution**, Plan-check + Verifier workflow (research off — audit covers discovery); model profile = inherit (ZCode has no Sonnet/Opus).

<!-- GSD:project-end -->

<!-- GSD:stack-start source:codebase/STACK.md -->

## Technology Stack

## Languages

- Go 1.27.4 - Payment hub binary (`cmd/paymux`), public website binary (`cmd/paymux-home`), provider connectors (`connectors/`), internal packages (`internal/`), public SDK packages (`pkg/`, `sdk/go/`)
- TypeScript / React 19 - Dashboard and marketing/home frontends under `frontend/`
- JavaScript (ESM) - JS SDK build (`sdk/js/`), webhook receiver example (`examples/webhook-receiver-js/`), optional in-process JS hooks via Goja
- YAML - OpenAPI spec (`docs/openapi.yaml`), Litestream/deploy configs
- Shell - Build/CI/scripts (`Makefile`, `scripts/ci.sh`, `install.sh`)
- Markdown - Operator docs embedded/served from `docs/`

## Runtime

- Go toolchain matching `go.mod` (`go 1.27.4`); production binaries built with `CGO_ENABLED=0` (static, no CGO)
- Bun 1.4.3 - Frontend package manager and build runner (`frontend/package.json` `packageManager`, CI `oven-sh/setup-bun`)
- Browser runtime for dashboard and public site assets (compiled/static; no Node required in production)
- Optional PostgreSQL 17 for tests/production scale-out (`Makefile` `test-pg`, CI Postgres service)
- Go modules - `go.mod` / `go.sum` at repo root (`module github.com/velixio/paymux`)
- Bun 1.4.3 for `frontend/` - Lockfile: `frontend/bun.lock` present (install with `--frozen-lockfile`)
- Separate Go module for Go SDK: `sdk/go/go.mod` (`github.com/velixio/paymux/sdk/go`, `go 1.24.0`)
- npm publish path for JS SDK: `sdk/js/package.json` (`@paymux-js/sdk`, Node `>=20` engines for consumers)

## Frameworks

- Go `net/http` stdlib server - Hub HTTP API, dashboard, checkout, provider webhooks (`internal/server`, `internal/httpapi`, `internal/dashboard`)
- React 19.3 + Vite 8 - Browser UIs (`frontend/dashboard/`, `frontend/home/`)
- TanStack React Router 1.x + TanStack React Query 5.x - Client routing and data fetching
- Radix UI + Tailwind CSS 4 + class-variance-authority - Dashboard component styling (shadcn-style primitives)
- Connector SDK - `pkg/connector` registration API used by every provider package under `connectors/`
- `go test` with `-race` - Primary backend suite (`Makefile` `test` / `test-pg`)
- Vitest 5 + Happy DOM + Testing Library - Frontend unit tests (`frontend/vitest.config.ts`)
- Playwright 1.64 - Browser E2E for home and dashboard (`frontend/playwright.*.config.ts`)
- Connector fuzz/conformance fixtures under each `connectors/*/testdata/`
- CI also runs `govulncheck`, `staticcheck`, gitleaks (`.github/workflows/ci.yml`)
- `Makefile` - `make build`, `make frontend`, `make docker`, `make ci`
- Vite 8 + `@vitejs/plugin-react` + `@tailwindcss/vite` - Frontend bundling
- TypeScript 7 - `bun run typecheck` before embedding assets
- Multi-stage Docker - `deploy/docker/Dockerfile` (Bun frontend stage → Go build → distroless runtime)
- Cosign-signed releases / GitHub Actions release workflow (`.github/workflows/release.yml`)

## Key Dependencies

- `modernc.org/sqlite` v1.61 - Pure-Go SQLite (keeps CGO off; Litestream-compatible)
- `github.com/jackc/pgx/v5` v5.11 - Pure-Go PostgreSQL driver via `database/sql` adapter
- `golang.org/x/crypto` v0.58 - argon2id password hashing, PKCS#12 for invoice PDF signing
- `github.com/dop251/goja` - Pure-Go ECMAScript VM for optional JS hooks (`pkg/jsvm`)
- `github.com/go-pdf/fpdf` v0.9 - Deterministic GST invoice PDFs (`internal/invoice/render`)
- React / Vite / TanStack stack - Dashboard and docs-site UI (embedded into Go binaries at build)
- `go.yaml.in/yaml/v3` - OpenAPI YAML → `/docs` API reference (`internal/apidocs`)
- `rsc.io/qr` - E-invoice QR encoding (`internal/qrcode`)
- `golang.org/x/term` - Echo-free CLI password prompts (`internal/cli`)
- Custom Prometheus text registry - `internal/metrics` (no prometheus client dependency)
- OIDC + MCP OAuth - Implemented with Go stdlib only (`internal/oidc`, `internal/mcp`); no `golang.org/x/oauth2` / JOSE modules

## Configuration

- Dotenv via `PAYMUX_ENV_FILE` (default `.env`); process env wins over file
- Templates: `.env.example` (dev), `.env.test.example` (test fixture overrides; `.env.test` gitignored)
- Critical vars: `PAYMUX_BASE_URL`, `PAYMUX_LISTEN`, `PAYMUX_DATA_DIR`, `PAYMUX_DATABASE_URL` (sqlite:// or postgres://), exactly one of `PAYMUX_MASTER_KEY` / `PAYMUX_MASTER_KEY_FILE`
- Optional: SMTP (`PAYMUX_SMTP_*`), OIDC (`PAYMUX_OIDC_*`), ops webhook (`PAYMUX_OPS_WEBHOOK_URL`), OTLP logs (`PAYMUX_OTLP_LOGS_*`), JS hooks (`PAYMUX_JS_HOOKS_*`), IP/VPN lookup (`PAYMUX_VPNAPI_KEY`, `PAYMUX_IP_LOOKUP_URL`)
- Authoritative bootstrap: `internal/config/config.go`; operator reference: `docs/configuration.md`
- `go.mod` / `go.sum` - Go module graph
- `frontend/package.json`, `frontend/bun.lock`, `frontend/*/vite.config.ts`, `frontend/tsconfig*.json`
- `deploy/docker/Dockerfile` + `Dockerfile.dockerignore`
- `deploy/Caddyfile`, `deploy/nginx/paymux.example.com.conf`, `deploy/paymux.service`, `deploy/litestream.yml`
- `docs/openapi.yaml` - Public API contract

## Platform Requirements

- macOS/Linux (primary; Windows possible with Go/Bun)
- Go 1.27.x matching `go.mod`, Bun 1.4.3+
- Optional Docker for PostgreSQL tests (`make test-pg` spins `postgres:17`)
- Copy `.env.example` → `.env`, set a real `PAYMUX_MASTER_KEY` (32-byte base64)
- `make build` or `make dev` (hub + public website); frontend hot-reload via `bun run --cwd frontend dev` / `dev:home`
- Single static Go binary (`bin/paymux`) with embedded dashboard assets; optional `bin/paymux-home` for public site
- Deploy as Docker image (`make docker` → distroless nonroot) or systemd unit (`deploy/paymux.service`) behind Caddy/nginx TLS
- SQLite under `PAYMUX_DATA_DIR` by default; PostgreSQL when scaling; Litestream for SQLite continuous backup to S3-compatible storage
- No Kubernetes/cluster requirement; sized for small-team self-hosting (see `docs/performance.md`)

<!-- GSD:stack-end -->

<!-- GSD:conventions-start source:CONVENTIONS.md -->

## Conventions

## Naming Patterns

- Go: short, lowercase package directories (`internal/core`, `pkg/connector`); file names are lowercase with optional underscores (`httpclient.go`, `callrecord.go`)
- Go tests: `*_test.go` colocated with the package; fuzz files are `fuzz_test.go`
- Connector packages live under `connectors/<provider>/` (e.g. `connectors/whop/`, `connectors/payu/`)
- Frontend TS/TSX: kebab-case module files (`section-tabs.tsx`, `theme-derive.ts`, `app-frame.tsx`)
- Frontend unit tests: `*.test.ts` / `*.test.tsx` beside source under `frontend/dashboard/src/`
- Frontend home unit tests: `*.spec.ts` under `frontend/home/src/`
- Playwright E2E: `*.spec.ts` in `frontend/dashboard/e2e/` and `frontend/home/tests/`
- Fixtures: `testdata/` directories next to the package that uses them
- Go: exported `PascalCase`, unexported `camelCase`; test helpers call `t.Helper()`
- Go tests: `TestThingDoesSomething` with descriptive prose in the name (e.g. `TestRegistrationRetryGetsAFreshMandateReference`)
- TypeScript: `camelCase` for functions; React components `PascalCase`
- Event/UI handlers: plain verbs (`submit`, `copy`) or descriptive test-local helpers (`login`, `openTabs`)
- Go: short idiomatic names (`db`, `ctx`, `err`, `t`); longer names for domain clarity (`providerRef`, `mandateReqs`)
- Constants: `PascalCase` for exported (`ValidConfig`), `camelCase`/`Mixed` for unexported package constants; env vars and CI flags are `UPPER_SNAKE` (`PAYMUX_TEST_POSTGRES_URL`, `PAYMUX_REQUIRE_PG`)
- Money amounts: integer minor units (`int64`), never floating point in domain code
- Go structs/interfaces: `PascalCase`, no `I` prefix (`Error`, `Router`, `ViewNode`)
- Sentinel errors: `Err` prefix (`ErrNotFound`, `ErrRejected`, `ErrInvalidState`)
- Typed errors: structs implementing `error` when payload matters (`ErrNotRefundable`, `ErrRateLimited`, `core.Error`)
- TypeScript: `PascalCase` for types/interfaces (`ViewNode`, `DashboardPage`); prefer `type` aliases for object shapes

## Code Style

- Go: `gofmt` only (enforced in `scripts/ci.sh` / `make fmt`); tabs for indentation
- TypeScript/React: Prettier is a dependency (`frontend/package.json`) but no committed Prettier config; match surrounding file style (2-space indent, double quotes observed in Vitest/Playwright sources)
- Line length: no hard limit; prefer readable wrapped argument lists over ultra-long lines
- Go: `go vet ./...`, `staticcheck` (pinned in `scripts/ci.sh`), `govulncheck`
- Architecture seams: `internal/seams` fails CI-relevant package tests when SQL leaks outside `internal/store`, connectors import non-`pkg/...`, settings bypass `internal/settings`, or `cmd/paymux/main.go` exceeds 25 code lines
- Frontend: TypeScript `strict: true` via `bun run --cwd frontend typecheck` (`tsc --noEmit` + `tsconfig.test.json`)
- No ESLint config in-repo; quality gate is typecheck + Vitest + Playwright
- Commit messages: `.githooks/commit-msg` and `scripts/ci.sh` reject `Co-Authored-By` / `Signed-Off-By` / `Generated-By` trailers (`AGENTS.md`)

## Import Organization

- Blank line between stdlib / external / module groups (gofmt-compatible)
- Blank imports only for side-effect drivers (e.g. `_ "github.com/jackc/pgx/v5/stdlib"` in storetest)
- `@/*` → `frontend/*` (`frontend/tsconfig.json`, `frontend/vitest.config.ts`)
- Prefer `@/` for shared `components/` and `lib/`; relative imports for same-package siblings
- Public SDK surface: `pkg/` (`pkg/connector`, `pkg/hub`, `pkg/framework`, `pkg/jsvm`)
- Private hub logic: `internal/`
- Connectors: `connectors/` — import only `pkg/...` and stdlib (enforced by seams)
- All SQL / DB drivers: only `internal/store` (pgx + modernc.org/sqlite directly — no usql middle layer)

## Error Handling

- Return `error`; wrap with `fmt.Errorf("...: %w", err)` when adding context
- Match with `errors.Is` / `errors.As` at API and dashboard boundaries
- Domain layer: wrap store/not-found into `core.Error` with a sentinel `Kind` (`internal/core/core.go`)
- Connectors: classify provider failures into `pkg/connector` sentinels (`ErrNotFound`, `ErrTemporary`, `ErrRejected`, …) — never leak secrets into messages
- HTTP/API: map domain/connector errors to status codes; redact and bound provider messages before responding
- Throw/return on invalid input, missing rows, state machine violations, provider rejection
- Treat webhooks as hints: verify signature, then fetch and match strictly; do not trust list filters alone
- Log (redacted) at service/handler boundaries; do not log credentials, PII, or raw card/UPI data

## Logging

- `log/slog` with JSON handler from `internal/logging.New`
- Automatic redaction of secret-looking keys and PII patterns (`internal/redact`)
- Structured attrs; secret key suffixes (`secret`, `token`, `api_key`, …) become `[REDACTED]`
- Discard logger in tests: `slog.New(slog.DiscardHandler)` via storetest helpers
- Never put credentials or customer PII in log fields, fixtures, or error strings that escape the process

## Comments

- Package comments on every package (`// Package core is the payments domain service…`)
- Explain *why* for money, security, and race rules; avoid narrating obvious code
- Document sentinel error meaning near the `var Err…` declaration
- Short JSDoc on non-obvious exported TS types/fields (`/** The page shows a one-time secret… */` in `frontend/dashboard/src/adapter.ts`)
- Not required for every function; prefer clear names
- Rare; prefer tracking work in specs under `docs/superpowers/` or issues
- Do not leave TODOs that weaken money-path or security behavior

## Function Design

- Prefer focused functions; extract helpers with `t.Helper()` in tests
- Keep `cmd/paymux/main.go` thin (≤25 code lines — seams rule)
- Lead with `context.Context` in Go APIs
- Pass `store.DB` / `store.Tx` / `store.Queryer` explicitly; do not hide global DB handles
- Amounts as `int64` minor units; currencies as strings
- Explicit `(T, error)` in Go; early return on errors (`t.Fatal` / `t.Fatalf` in tests)
- Domain methods commit state + ledger + events + jobs in **one** transaction (transactional outbox)

## Module Design

- Go: export only the public API of the package; use `package foo_test` black-box tests when testing the exported surface; use `package foo` for white-box / internal helpers (`*_internal_test.go` pattern exists)
- TypeScript: named exports preferred; keep page adapters and runtime hooks in dedicated modules
- Not a dominant pattern; import concrete files/packages
- Merchant SDKs are separate modules: `sdk/go`, `sdk/js`
- Integer minor units; rounding via `internal/tax` big.Int helpers
- Idempotent retries for requests, jobs, and webhooks
- Org/app/mode scoping on every store query; IDOR is a review failure
- Dashboard handlers go through `authed(<action>)`; state-changing routes check CSRF
- Frontend: no `dangerouslySetInnerHTML` with server data; pages usable at 360px and keyboard-only

<!-- GSD:conventions-end -->

<!-- GSD:architecture-start source:ARCHITECTURE.md -->

## Architecture

## Pattern Overview

- Single-process payment hub binary (`cmd/paymux`) — API, dashboard, hosted pay pages, inbound/outbound webhooks, and background jobs in one process
- Layered MVVC-style Go packages: HTTP/CLI entry → domain services → `internal/store` (sole SQL owner) → SQLite or PostgreSQL via native drivers
- Public connector SDK in `pkg/connector`; gateway implementations live in `connectors/*` and may import only `pkg/...` (enforced by `internal/seams`)
- Thin `main.go` (≤25 code lines); composition and wiring live in `pkg/hub`
- Dual frontends: operational React dashboard embedded into the hub; independent marketing/docs site (`cmd/paymux-home`)

## Layers

- Purpose: Process startup, signal handling, command dispatch, env/config loading
- Location: `cmd/paymux/`, `cmd/paymux-home/`, `cmd/paymux-e2eseed/`, `internal/cli/`
- Contains: Thin mains, connector blank-imports (`cmd/paymux/connectors.go`), CLI commands (`serve`, `migrate`, `app`, `provider`, …)
- Depends on: `pkg/hub`, `pkg/framework`, `internal/config`, `internal/store`
- Used by: Operators, CI, custom framework binaries
- Purpose: Construct the running application — open DB, migrate, wire services, register routes, start listeners and job workers
- Location: `pkg/hub/` (`paymux.go`, `hooks.go`, metrics/purge helpers)
- Contains: `hub.App`, `Start`, option hooks, Go event hooks, JS runtime bridge
- Depends on: Nearly all `internal/*` packages and `pkg/connector`
- Used by: `internal/cli` (stock binary), `pkg/framework` (custom binaries)
- Purpose: Expose public API, hosted checkout, dashboard, docs, health, and provider webhook ingress
- Location: `internal/httpapi/`, `internal/server/`, `internal/dashboard/`, `internal/paypage/`, `internal/inbound/`, `internal/web/`, `internal/apidocs/`, `internal/mcp/`
- Contains: `/v1` JSON handlers, middleware mux, Go HTML dashboard + React shell host, pay-page routes, `POST /hooks/{provider_account_id}`
- Depends on: Domain services (`core`, `checkout`, `invoice`, …), `store`, `auth`/`authz`, `settings`
- Used by: Merchant backends, browsers, payment providers, operators
- Purpose: Business logic for payments, refunds, disputes, subscriptions, payouts, routing, reconciliation, tax/invoicing
- Location: `internal/core/`, `internal/checkout/`, `internal/routing/`, `internal/disputes/`, `internal/subscriptions/`, `internal/payouts/`, `internal/invoice/`, `internal/paylinks/`, `internal/reconcile/`, `internal/fees/`, `internal/tax/`, `internal/billing/`
- Contains: Services that mutate domain state inside store transactions; state machines under `internal/core/state/`
- Depends on: `internal/store`, `internal/jobs`, `internal/events`, `internal/settings`, `internal/connectors` (live connector instances)
- Used by: HTTP API, pay pages, inbound job processors, CLI tools, hooks
- Purpose: Adapt external payment gateways to a uniform interface; isolate provider HTTP from hub internals
- Location: `pkg/connector/` (public SDK + registry), `connectors/*` (implementations), `internal/connectors/` (account lifecycle, HTTP clients, verifiers, metrics)
- Contains: `Connector` interface and optional capability interfaces; `Register`/`Lookup`; per-gateway packages (stripe, razorpay, …); remote HTTP connector
- Depends on: Stdlib + `pkg/...` only from `connectors/*` (seam rule)
- Used by: Checkout flow, inbound verification, reconcile/fees/disputes/subscriptions/payouts
- Purpose: All SQL, migrations, dialect differences, and transactional writes
- Location: `internal/store/`, `internal/store/dialect/`, `internal/migrations/{sqlite,postgres}/`
- Contains: `store.DB`, entity CRUD, ledger, idempotency, jobs tables; SQLite (`modernc.org/sqlite`) and Postgres (`jackc/pgx/v5`) openers
- Depends on: DB drivers only (no higher-layer imports for SQL)
- Used by: Every domain service; **no other package may import `database/sql` or DB drivers** (`internal/seams`)
- Purpose: Durable background work and event fan-out after commit
- Location: `internal/jobs/`, `internal/outbound/`, `internal/events/`, `internal/notify/`, `internal/housekeeping/`
- Contains: DB-backed job queue + schedules; Standard Webhooks delivery with retries/SSRF guard; ops email/Telegram alerts
- Depends on: `store`, `secrets`, settings/config
- Used by: Domain services (emit + enqueue in same TX), hub startup (`Register` workers)
- Purpose: Operator UI and public marketing/docs site (client-only Vite builds)
- Location: `frontend/dashboard/`, `frontend/home/`, shared `frontend/components/`, `frontend/lib/`
- Contains: TanStack Router/Query dashboard adapter over existing Go HTML forms; home site pages; Playwright/Vitest configs
- Depends on: Built assets embedded into Go (`web/static/dashboard`, `cmd/paymux-home/dist`); no separate backend API for dashboard
- Used by: Hub dashboard routes; `paymux-home` static server
- Purpose: Merchant client libraries and custom binary extension points
- Location: `sdk/go/`, `sdk/js/`, `pkg/framework/`, `pkg/jsvm/`, `examples/`
- Contains: Go/JS API + webhook clients; `framework.Main` / `OnSetup`; JS hooks VM; sample framework/remote-connector apps
- Depends on: Hub HTTP API contract (`docs/openapi.yaml`); for framework mode, `pkg/hub` + blank-imported connectors
- Used by: Merchant apps and operators building custom `paymux` binaries

## Data Flow

- Durable state in SQLite or PostgreSQL via `internal/store` (WAL SQLite single-writer; Postgres when scaled)
- Payment/attempt/dispute/subscription state machines in `internal/core/state`
- Policy/config values through `internal/settings` only (not raw `store.Get/Set*Setting` outside settings)
- Secrets sealed with master key (`internal/secrets`); redaction in logs (`internal/redact`, `internal/dblog`)
- Job queue and schedules are DB-backed; process restart resumes work
- Frontend dashboard is mostly server-driven (adapter over Go forms); React Query cache is ephemeral

## Key Abstractions

- Purpose: Runnable Paymux instance — composition root for serve mode
- Examples: `pkg/hub/paymux.go`, hooks in `pkg/hub/hooks.go`
- Pattern: Options (`WithLogger`, `WithVerifiers`, …) + `Start(ctx)` lifecycle
- Purpose: Payment/refund domain operations; every mutation in one transactional unit
- Examples: `internal/core/core.go`, `payments.go`, `refunds.go`, `attempts.go`
- Pattern: Domain service with typed errors (`ErrNotFound`, `ErrNoRoute`, …) and injectable `Router`
- Purpose: Exclusive owner of SQL and dialect behavior
- Examples: `internal/store/open_sqlite.go`, `open_postgres.go`, entity files (`payments.go`, `ledger.go`, …)
- Pattern: Repository/data-access package; migrations applied from embedded FS
- Purpose: Uniform gateway adapter; optional caps for refunds, disputes, subscriptions, payouts, etc.
- Examples: `pkg/connector/connector.go`, `connectors/stripe/`, `connectors/razorpay/`, `connectors/remote/`
- Pattern: Interface segregation + global `Register` in `init()` + factory from sealed config
- Purpose: Durable async work (webhook process, deliveries, renewals, reconcile, housekeeping)
- Examples: `internal/jobs/queue.go`, `schedule.go`
- Pattern: DB-backed queue with named kinds and periodic schedules
- Purpose: Persist domain events and deliver merchant webhooks after commit
- Examples: `internal/events/`, `internal/outbound/outbound.go`, `stdwebhooks/`
- Pattern: Emitter interface; outbound implements delivery with retries and SSRF guard
- Purpose: Typed org/app policy reads/writes (sole caller of settings store helpers)
- Examples: `internal/settings/settings.go`, `defs.go`
- Pattern: Resolver/facade over store settings tables
- Purpose: Build a custom binary with the same CLI as stock paymux plus hooks/extra connectors
- Examples: `pkg/framework/framework.go`, `examples/framework/`
- Pattern: Library entry that blank-imports built-ins and calls `cli.RunWith`

## Entry Points

- Location: `cmd/paymux/main.go` (+ `connectors.go` blank-imports)
- Triggers: `paymux` / `paymux serve` / other CLI subcommands
- Responsibilities: Signal context, delegate to `internal/cli.Run`, exit with code
- Location: `cmd/paymux-home/main.go`
- Triggers: `paymux-home -listen …`
- Responsibilities: Serve embedded Vite build + docs catalog; `/healthz`; no hub DB/API
- Location: Operator `main` calling `pkg/framework.Main`, or `paymux build --with`
- Triggers: Same CLI surface as stock paymux
- Responsibilities: Register hooks via setup / `OnSetup`; optionally blank-import extra connectors
- Location: `cmd/paymux-e2eseed/`
- Triggers: Test/setup tooling
- Responsibilities: Seed data for end-to-end scenarios
- Location: `sdk/go/`, `sdk/js/`
- Triggers: Merchant application code
- Responsibilities: Call `/v1` and verify outbound webhooks — not hub internals

## Error Handling

- `core.Error` wraps a kind (`ErrInvalid`, `ErrNotFound`, `ErrInvalidState`, …) for `errors.Is` matching (`internal/core/core.go`)
- `httpapi` returns consistent API error shape; provider messages redacted before client response
- Inbound: verification failures rate-limited; unsigned events may store and fetch-only; handler stays fast
- Outbound webhook failures retry on schedule; do not reverse committed payments
- Hooks after commit: errors/panics → ops alert (`hook.failed`); payment already durable
- CLI commands print to stderr and return non-zero exit codes

## Cross-Cutting Concerns

- `log/slog` throughout; hub default redacts secrets to stderr
- Optional dual write to DB error log (`internal/dblog`) for dashboard search by request id
- Request context enrichment via `internal/logctx`
- Strict JSON decoding in `httpapi` (`strictjson.go`); body size caps
- Connector request validation in `pkg/connector/validate.go`
- Settings definitions and typed getters in `internal/settings`
- Merchant API: Bearer API keys with scopes (`internal/authz`, `httpapi.RouteScopes`)
- Dashboard: session auth, roles, 2FA (`internal/auth`, dashboard handlers); OIDC optional (`internal/oidc`)
- Provider webhooks: per-account signature verification
- Outbound to merchants: Standard Webhooks signing (`internal/outbound/stdwebhooks`)
- `internal/seams` tests: SQL only in `internal/store`; connectors import only `pkg/...`; thin `cmd/paymux/main.go`; settings via resolver
- Documented in `docs/development.md`
- Master-key sealed secrets (`internal/secrets`); SSRF guards on outbound/connector HTTP (`pkg/connector/guard.go`, `internal/outbound/ssrf.go`)
- Trusted-proxy aware client IP (`internal/clientip`); CSP reports on hosted pages

<!-- GSD:architecture-end -->

<!-- GSD:skills-start source:skills/ -->

## Project Skills

No project skills found. Add skills to any of: `.claude/skills/`, `.agents/skills/`, `.cursor/skills/`, `.github/skills/`, or `.codex/skills/` with a `SKILL.md` index file.
<!-- GSD:skills-end -->

<!-- GSD:workflow-start source:GSD defaults -->

## GSD Workflow Enforcement

Before using Edit, Write, or other file-changing tools, start work through a GSD command so planning artifacts and execution context stay in sync.

Use these entry points:

- `/gsd:quick` for small fixes, doc updates, and ad-hoc tasks
- `/gsd:debug` for investigation and bug fixing
- `/gsd:execute-phase` for planned phase work

Do not make direct repo edits outside a GSD workflow unless the user explicitly asks to bypass it.
<!-- GSD:workflow-end -->

<!-- GSD:profile-start -->

## Developer Profile

> Profile not yet configured. Run `/gsd:profile-user` to generate your developer profile.
> This section is managed by `generate-claude-profile` -- do not edit manually.
<!-- GSD:profile-end -->
