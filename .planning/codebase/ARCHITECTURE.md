# Architecture

**Analysis Date:** 2026-12-06

## Pattern Overview

**Overall:** Monolithic Go payment orchestration hub (Paymux / xPay) with optional framework embedding, blank-import connector plugins, and separate React frontends

**Key Characteristics:**
- Single-process payment hub binary (`cmd/paymux`) — API, dashboard, hosted pay pages, inbound/outbound webhooks, and background jobs in one process
- Layered MVVC-style Go packages: HTTP/CLI entry → domain services → `internal/store` (sole SQL owner) → SQLite or PostgreSQL via native drivers
- Public connector SDK in `pkg/connector`; gateway implementations live in `connectors/*` and may import only `pkg/...` (enforced by `internal/seams`)
- Thin `main.go` (≤25 code lines); composition and wiring live in `pkg/hub`
- Dual frontends: operational React dashboard embedded into the hub; independent marketing/docs site (`cmd/paymux-home`)

## Layers

**Entry / CLI Layer:**
- Purpose: Process startup, signal handling, command dispatch, env/config loading
- Location: `cmd/paymux/`, `cmd/paymux-home/`, `cmd/paymux-e2eseed/`, `internal/cli/`
- Contains: Thin mains, connector blank-imports (`cmd/paymux/connectors.go`), CLI commands (`serve`, `migrate`, `app`, `provider`, …)
- Depends on: `pkg/hub`, `pkg/framework`, `internal/config`, `internal/store`
- Used by: Operators, CI, custom framework binaries

**Composition / Hub Layer:**
- Purpose: Construct the running application — open DB, migrate, wire services, register routes, start listeners and job workers
- Location: `pkg/hub/` (`paymux.go`, `hooks.go`, metrics/purge helpers)
- Contains: `hub.App`, `Start`, option hooks, Go event hooks, JS runtime bridge
- Depends on: Nearly all `internal/*` packages and `pkg/connector`
- Used by: `internal/cli` (stock binary), `pkg/framework` (custom binaries)

**HTTP Presentation Layer:**
- Purpose: Expose public API, hosted checkout, dashboard, docs, health, and provider webhook ingress
- Location: `internal/httpapi/`, `internal/server/`, `internal/dashboard/`, `internal/paypage/`, `internal/inbound/`, `internal/web/`, `internal/apidocs/`, `internal/mcp/`
- Contains: `/v1` JSON handlers, middleware mux, Go HTML dashboard + React shell host, pay-page routes, `POST /hooks/{provider_account_id}`
- Depends on: Domain services (`core`, `checkout`, `invoice`, …), `store`, `auth`/`authz`, `settings`
- Used by: Merchant backends, browsers, payment providers, operators

**Domain Service Layer:**
- Purpose: Business logic for payments, refunds, disputes, subscriptions, payouts, routing, reconciliation, tax/invoicing
- Location: `internal/core/`, `internal/checkout/`, `internal/routing/`, `internal/disputes/`, `internal/subscriptions/`, `internal/payouts/`, `internal/invoice/`, `internal/paylinks/`, `internal/reconcile/`, `internal/fees/`, `internal/tax/`, `internal/billing/`
- Contains: Services that mutate domain state inside store transactions; state machines under `internal/core/state/`
- Depends on: `internal/store`, `internal/jobs`, `internal/events`, `internal/settings`, `internal/connectors` (live connector instances)
- Used by: HTTP API, pay pages, inbound job processors, CLI tools, hooks

**Connector Boundary Layer:**
- Purpose: Adapt external payment gateways to a uniform interface; isolate provider HTTP from hub internals
- Location: `pkg/connector/` (public SDK + registry), `connectors/*` (implementations), `internal/connectors/` (account lifecycle, HTTP clients, verifiers, metrics)
- Contains: `Connector` interface and optional capability interfaces; `Register`/`Lookup`; per-gateway packages (stripe, razorpay, …); remote HTTP connector
- Depends on: Stdlib + `pkg/...` only from `connectors/*` (seam rule)
- Used by: Checkout flow, inbound verification, reconcile/fees/disputes/subscriptions/payouts

**Persistence Layer:**
- Purpose: All SQL, migrations, dialect differences, and transactional writes
- Location: `internal/store/`, `internal/store/dialect/`, `internal/migrations/{sqlite,postgres}/`
- Contains: `store.DB`, entity CRUD, ledger, idempotency, jobs tables; SQLite (`modernc.org/sqlite`) and Postgres (`jackc/pgx/v5`) openers
- Depends on: DB drivers only (no higher-layer imports for SQL)
- Used by: Every domain service; **no other package may import `database/sql` or DB drivers** (`internal/seams`)

**Async / Messaging Layer:**
- Purpose: Durable background work and event fan-out after commit
- Location: `internal/jobs/`, `internal/outbound/`, `internal/events/`, `internal/notify/`, `internal/housekeeping/`
- Contains: DB-backed job queue + schedules; Standard Webhooks delivery with retries/SSRF guard; ops email/Telegram alerts
- Depends on: `store`, `secrets`, settings/config
- Used by: Domain services (emit + enqueue in same TX), hub startup (`Register` workers)

**Frontend Layer:**
- Purpose: Operator UI and public marketing/docs site (client-only Vite builds)
- Location: `frontend/dashboard/`, `frontend/home/`, shared `frontend/components/`, `frontend/lib/`
- Contains: TanStack Router/Query dashboard adapter over existing Go HTML forms; home site pages; Playwright/Vitest configs
- Depends on: Built assets embedded into Go (`web/static/dashboard`, `cmd/paymux-home/dist`); no separate backend API for dashboard
- Used by: Hub dashboard routes; `paymux-home` static server

**Public SDK / Extensibility Layer:**
- Purpose: Merchant client libraries and custom binary extension points
- Location: `sdk/go/`, `sdk/js/`, `pkg/framework/`, `pkg/jsvm/`, `examples/`
- Contains: Go/JS API + webhook clients; `framework.Main` / `OnSetup`; JS hooks VM; sample framework/remote-connector apps
- Depends on: Hub HTTP API contract (`docs/openapi.yaml`); for framework mode, `pkg/hub` + blank-imported connectors
- Used by: Merchant apps and operators building custom `paymux` binaries

## Data Flow

**Create payment + checkout (merchant → provider):**

1. Merchant calls `POST /v1/payments` (`internal/httpapi`) with Bearer API key + optional `Idempotency-Key`
2. `httpapi` authenticates/scopes via `internal/authz`, validates JSON, calls `core.Service`
3. `core` checks routing (`internal/routing` / checkout router), fraud/settings, writes payment in a store transaction (version bump, ledger, events, jobs)
4. Response includes `checkout_url`; customer hits hosted pay page (`internal/paypage`) or JS SDK
5. `checkout.Service` selects provider account, calls live connector `CreateCheckout`, records attempt
6. Customer completes payment at the provider; browser return is navigational only

**Provider webhook → authoritative state:**

1. Provider posts to `POST /hooks/{provider_account_id}` (`internal/inbound`)
2. Handler verifies signature via connector verifier, stores raw event, deduplicates, enqueues `provider_event.process` (or fetch-only), returns quickly
3. Job worker re-fetches provider truth (`FetchPayment` / related), applies attempt snapshot through `core` state machines
4. Same store transaction commits ledger + domain event + outbound/job enqueue
5. `internal/outbound` delivers Standard Webhooks to merchant endpoints; Go/JS hooks run from job queue after commit

**CLI serve startup:**

1. `cmd/paymux/main.go` → `internal/cli.Run` (default command `serve`)
2. Config from env / `.env`; `hub.App.Start` opens DB, migrates, bootstraps settings
3. Wires core, connectors, inbound/outbound, dashboard, API, pay pages, job schedules
4. Serves public mux (+ optional internal metrics/pprof listener); blocks until context cancel

**State Management:**
- Durable state in SQLite or PostgreSQL via `internal/store` (WAL SQLite single-writer; Postgres when scaled)
- Payment/attempt/dispute/subscription state machines in `internal/core/state`
- Policy/config values through `internal/settings` only (not raw `store.Get/Set*Setting` outside settings)
- Secrets sealed with master key (`internal/secrets`); redaction in logs (`internal/redact`, `internal/dblog`)
- Job queue and schedules are DB-backed; process restart resumes work
- Frontend dashboard is mostly server-driven (adapter over Go forms); React Query cache is ephemeral

## Key Abstractions

**hub.App:**
- Purpose: Runnable Paymux instance — composition root for serve mode
- Examples: `pkg/hub/paymux.go`, hooks in `pkg/hub/hooks.go`
- Pattern: Options (`WithLogger`, `WithVerifiers`, …) + `Start(ctx)` lifecycle

**core.Service:**
- Purpose: Payment/refund domain operations; every mutation in one transactional unit
- Examples: `internal/core/core.go`, `payments.go`, `refunds.go`, `attempts.go`
- Pattern: Domain service with typed errors (`ErrNotFound`, `ErrNoRoute`, …) and injectable `Router`

**store.DB:**
- Purpose: Exclusive owner of SQL and dialect behavior
- Examples: `internal/store/open_sqlite.go`, `open_postgres.go`, entity files (`payments.go`, `ledger.go`, …)
- Pattern: Repository/data-access package; migrations applied from embedded FS

**connector.Connector (+ capability interfaces):**
- Purpose: Uniform gateway adapter; optional caps for refunds, disputes, subscriptions, payouts, etc.
- Examples: `pkg/connector/connector.go`, `connectors/stripe/`, `connectors/razorpay/`, `connectors/remote/`
- Pattern: Interface segregation + global `Register` in `init()` + factory from sealed config

**jobs.Queue:**
- Purpose: Durable async work (webhook process, deliveries, renewals, reconcile, housekeeping)
- Examples: `internal/jobs/queue.go`, `schedule.go`
- Pattern: DB-backed queue with named kinds and periodic schedules

**events.Emitter / outbound.Service:**
- Purpose: Persist domain events and deliver merchant webhooks after commit
- Examples: `internal/events/`, `internal/outbound/outbound.go`, `stdwebhooks/`
- Pattern: Emitter interface; outbound implements delivery with retries and SSRF guard

**settings.Service:**
- Purpose: Typed org/app policy reads/writes (sole caller of settings store helpers)
- Examples: `internal/settings/settings.go`, `defs.go`
- Pattern: Resolver/facade over store settings tables

**framework.Main:**
- Purpose: Build a custom binary with the same CLI as stock paymux plus hooks/extra connectors
- Examples: `pkg/framework/framework.go`, `examples/framework/`
- Pattern: Library entry that blank-imports built-ins and calls `cli.RunWith`

## Entry Points

**Payment hub binary:**
- Location: `cmd/paymux/main.go` (+ `connectors.go` blank-imports)
- Triggers: `paymux` / `paymux serve` / other CLI subcommands
- Responsibilities: Signal context, delegate to `internal/cli.Run`, exit with code

**Public website binary:**
- Location: `cmd/paymux-home/main.go`
- Triggers: `paymux-home -listen …`
- Responsibilities: Serve embedded Vite build + docs catalog; `/healthz`; no hub DB/API

**Framework / custom binary:**
- Location: Operator `main` calling `pkg/framework.Main`, or `paymux build --with`
- Triggers: Same CLI surface as stock paymux
- Responsibilities: Register hooks via setup / `OnSetup`; optionally blank-import extra connectors

**E2E seed tool:**
- Location: `cmd/paymux-e2eseed/`
- Triggers: Test/setup tooling
- Responsibilities: Seed data for end-to-end scenarios

**Merchant SDKs:**
- Location: `sdk/go/`, `sdk/js/`
- Triggers: Merchant application code
- Responsibilities: Call `/v1` and verify outbound webhooks — not hub internals

## Error Handling

**Strategy:** Typed domain errors at the service boundary; HTTP layer maps them to uniform JSON errors; webhooks and hooks isolate failures so money state is not rolled back by delivery/hook errors

**Patterns:**
- `core.Error` wraps a kind (`ErrInvalid`, `ErrNotFound`, `ErrInvalidState`, …) for `errors.Is` matching (`internal/core/core.go`)
- `httpapi` returns consistent API error shape; provider messages redacted before client response
- Inbound: verification failures rate-limited; unsigned events may store and fetch-only; handler stays fast
- Outbound webhook failures retry on schedule; do not reverse committed payments
- Hooks after commit: errors/panics → ops alert (`hook.failed`); payment already durable
- CLI commands print to stderr and return non-zero exit codes

## Cross-Cutting Concerns

**Logging:**
- `log/slog` throughout; hub default redacts secrets to stderr
- Optional dual write to DB error log (`internal/dblog`) for dashboard search by request id
- Request context enrichment via `internal/logctx`

**Validation:**
- Strict JSON decoding in `httpapi` (`strictjson.go`); body size caps
- Connector request validation in `pkg/connector/validate.go`
- Settings definitions and typed getters in `internal/settings`

**Authentication:**
- Merchant API: Bearer API keys with scopes (`internal/authz`, `httpapi.RouteScopes`)
- Dashboard: session auth, roles, 2FA (`internal/auth`, dashboard handlers); OIDC optional (`internal/oidc`)
- Provider webhooks: per-account signature verification
- Outbound to merchants: Standard Webhooks signing (`internal/outbound/stdwebhooks`)

**Architecture enforcement:**
- `internal/seams` tests: SQL only in `internal/store`; connectors import only `pkg/...`; thin `cmd/paymux/main.go`; settings via resolver
- Documented in `docs/development.md`

**Secrets & security:**
- Master-key sealed secrets (`internal/secrets`); SSRF guards on outbound/connector HTTP (`pkg/connector/guard.go`, `internal/outbound/ssrf.go`)
- Trusted-proxy aware client IP (`internal/clientip`); CSP reports on hosted pages

---

*Architecture analysis: 2026-12-06*
*Update when major patterns change*
