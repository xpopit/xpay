# Codebase Structure

**Analysis Date:** 2026-12-06

## Directory Layout

```
xPay/
├── cmd/                    # Go binary entry points
│   ├── paymux/             # Payment hub (thin main + connector imports)
│   ├── paymux-home/        # Public marketing/docs static server
│   └── paymux-e2eseed/     # E2E seed utility
├── internal/               # Private hub packages (not importable by connectors)
│   ├── cli/                # CLI command implementations
│   ├── core/               # Payment domain + state machines
│   ├── store/              # Sole SQL / DB access layer
│   ├── httpapi/            # Public /v1 JSON API
│   ├── server/             # HTTP mux, middleware, health
│   ├── dashboard/          # Operator dashboard (Go + React host)
│   ├── inbound/            # Provider webhook ingress
│   ├── outbound/           # Merchant webhook delivery
│   ├── connectors/         # Live connector account management
│   ├── checkout/           # Checkout / attempt orchestration
│   ├── seams/              # Architecture import-rule tests
│   ├── migrations/         # Embedded SQL migrations
│   └── …                   # Domain modules (invoice, routing, jobs, …)
├── pkg/                    # Public Go packages (connectors may import)
│   ├── connector/          # Connector SDK, registry, HTTP helpers
│   ├── hub/                # Composition root / App lifecycle
│   ├── framework/          # Custom-binary entry (hooks + built-ins)
│   ├── jsvm/               # JavaScript hooks runtime
│   └── bincountry/         # BIN → country data
├── connectors/             # Built-in gateway implementations
│   ├── stripe/ razorpay/ cashfree/ payu/ zoho/ whop/ paddle/
│   ├── simulator/          # Local fake provider
│   └── remote/             # Signed HTTP remote connector
├── frontend/               # Bun monorepo for React UIs
│   ├── dashboard/          # Operator React shell (Vite)
│   ├── home/               # Marketing/docs site (Vite)
│   ├── components/         # Shared shadcn/ui
│   └── lib/                # Shared frontend helpers
├── web/                    # Embedded Go templates, themes, static assets
├── sdk/                    # Merchant client SDKs (go/, js/)
├── examples/               # Sample apps (framework, API client, webhooks)
├── docs/                   # Product & developer documentation + OpenAPI
├── deploy/                 # Docker, nginx, Caddy, systemd, Litestream
├── scripts/                # CI, release, worktrees, fuzz, smoke
├── paymux-thai/            # Related sibling/local tree (not core hub)
├── Makefile                # build / test / ci / frontend targets
├── go.mod                  # Module github.com/velixio/paymux
└── README.md               # Product overview
```

## Directory Purposes

**cmd/**
- Purpose: Process entry points only; keep mains thin
- Contains: `main.go` packages and embed assets for home
- Key files: `cmd/paymux/main.go`, `cmd/paymux/connectors.go`, `cmd/paymux-home/main.go`
- Subdirectories: One directory per binary

**internal/**
- Purpose: All private application logic for the payment hub
- Contains: Domain services, HTTP, CLI, store, auth, jobs, dashboard, etc.
- Key files: `internal/cli/cli.go`, `internal/core/core.go`, `internal/store/*.go`, `internal/httpapi/httpapi.go`, `internal/seams/seams.go`
- Subdirectories: Feature packages (plural or domain names); co-located `*_test.go`; some `testdata/`

**pkg/**
- Purpose: Public import surface for connectors and custom binaries
- Contains: Connector SDK, hub App, framework Main, JS VM, BIN data
- Key files: `pkg/connector/connector.go`, `pkg/connector/registry.go`, `pkg/hub/paymux.go`, `pkg/framework/framework.go`
- Subdirectories: `connector/wire/` (remote connector protocol), `connector/connectortest/`, `connector/money/`

**connectors/**
- Purpose: Built-in payment gateway adapters registered via `init()`
- Contains: One package per gateway; conformance/sandbox tests; fuzz corpora under `testdata/`
- Key files: Per-connector root `.go` (e.g. `connectors/stripe/stripe.go`, `webhook.go`)
- Subdirectories: Gateway name folders only; must not import `internal/...`

**frontend/**
- Purpose: Client-only React UIs built with Bun + Vite
- Contains: Dashboard and home apps, shared UI, Playwright/Vitest config
- Key files: `frontend/package.json`, `frontend/dashboard/src/adapter.ts`, `frontend/dashboard/src/main.tsx`, `frontend/home/src/`
- Subdirectories: `dashboard/`, `home/`, `components/ui/`, `lib/`

**web/**
- Purpose: Server-rendered templates, i18n, themes, and static files embedded into the hub
- Contains: Go `embed`, HTML templates, CSS/JS static, theme packs, built dashboard assets path
- Key files: `web/embed.go`, `web/templates/`, `web/themes/`, `web/static/`
- Subdirectories: `static/dashboard/` (frontend build output for hub embed)

**sdk/**
- Purpose: External merchant SDKs consuming the public API
- Contains: Go module client; JS/TS package under Bun
- Key files: `sdk/go/client.go`, `sdk/go/webhooks.go`, `sdk/js/src/index.ts`
- Subdirectories: `go/`, `js/`

**examples/**
- Purpose: Runnable samples for extending or integrating Paymux
- Contains: Framework-mode hub, remote connector, API clients, webhook receivers
- Key files: `examples/framework/`, `examples/remote-connector/`, `examples/api-client/`
- Subdirectories: One example per concern

**docs/**
- Purpose: Human docs, OpenAPI, architecture rules, security/runbooks
- Contains: Markdown guides, `openapi.yaml`, design assets, link/workflow tests
- Key files: `docs/development.md`, `docs/extending.md`, `docs/connectors.md`, `docs/payments.md`, `docs/openapi.yaml`
- Subdirectories: `design/`, `superpowers/`

**deploy/**
- Purpose: Production packaging and reverse-proxy samples
- Contains: Docker, nginx, Caddyfile, systemd unit, Litestream config
- Key files: `deploy/docker/`, `deploy/nginx/`, `deploy/paymux.service`
- Subdirectories: `docker/`, `nginx/`

**scripts/**
- Purpose: Automation for CI shards, release, worktrees, smoke/fuzz
- Contains: Shell/TS helpers invoked by Makefile and GitHub Actions
- Key files: `scripts/ci.sh`, `scripts/release.sh`, `scripts/worktrees.sh`
- Subdirectories: `smoke/`, `apisnap/`, `capmatrix/` as needed

**internal/migrations/**
- Purpose: Versioned SQL schema for both dialects
- Contains: Embedded migration files
- Key files: `internal/migrations/embed.go`, `sqlite/`, `postgres/`
- Subdirectories: `sqlite/`, `postgres/`

**internal/seams/**
- Purpose: Enforce architectural boundaries in tests
- Contains: Import scanners + negative/positive fixtures under `testdata/`
- Key files: `seams.go`, `seams_test.go`
- Subdirectories: `testdata/{sqlleak,connleak,fatmain,settingsleak,clean,pgxleak}/`

## Key File Locations

**Entry Points:**
- `cmd/paymux/main.go` — Hub process entry (signals → `cli.Run`)
- `cmd/paymux/connectors.go` — Blank-import built-in connectors (keeps main thin)
- `cmd/paymux-home/main.go` — Public website static server
- `pkg/framework/framework.go` — Custom binary `Main` / `Run` / `OnSetup`
- `frontend/dashboard/src/main.tsx` — React dashboard bootstrap
- `frontend/home/src/` — Home site sources

**Configuration:**
- `.env.example` — Documented env vars (do not commit secrets)
- `internal/config/` — Config loading and validation
- `go.mod` / `go.sum` — Go module and deps
- `frontend/package.json` — Bun frontend workspace
- `Makefile` — Build, test, CI, worktrees
- `docs/configuration.md` — Operator-facing config reference

**Core Logic:**
- `pkg/hub/paymux.go` — Wire-up and HTTP route registration
- `internal/core/` — Payments, refunds, attempts, bootstrap
- `internal/core/state/` — Payment/attempt/dispute/subscription state machines
- `internal/checkout/` — Provider attempt flow + routing integration
- `internal/store/` — All SQL and DB open/migrate
- `internal/httpapi/` — `/v1` routes and scopes
- `internal/inbound/` — Provider webhook handler
- `internal/outbound/` — Merchant webhook emitter
- `pkg/connector/` — Public connector interfaces and registry
- `connectors/*` — Gateway implementations

**Testing:**
- Co-located `*_test.go` beside packages (Go convention)
- `internal/store/storetest/` — Shared DB test helpers (when present under store)
- `pkg/connector/connectortest/` — Connector conformance helpers
- `frontend/**/*.test.ts(x)` — Vitest unit tests
- `frontend/dashboard/e2e/` — Playwright dashboard flows
- `frontend/home/tests/` — Home site tests
- `docs/*_test.go` — Doc link / workflow integrity tests
- `scripts/fuzz.sh`, connector `testdata/fuzz/` — Fuzz corpora

**Documentation:**
- `README.md` — Product pitch and quick start
- `docs/development.md` — Build/test + architecture rules
- `docs/extending.md` — Hooks, framework mode, `paymux build --with`
- `docs/connectors.md` — Writing connectors
- `docs/api-guide.md` / `docs/openapi.yaml` — API contract
- `AGENTS.md` — Agent commit identity rules

## Naming Conventions

**Files:**
- Go: `snake` package dirs; source files lowercase words (`httpapi.go`, `open_sqlite.go`)
- Tests: `*_test.go` co-located; fuzz under `testdata/fuzz/FuzzName/`
- Frontend: kebab or camel component files (`command-bar.tsx`, `adapter.ts`); tests `*.test.ts(x)`
- Docs: kebab-case markdown (`provider-verification.md`)

**Directories:**
- Go packages: short lowercase names (`core`, `httpapi`, `paypage`); plural for collections (`connectors`, `subscriptions`)
- Connectors: gateway id matching registry name (`stripe`, `razorpay`, `cashfree`)
- Frontend apps: `dashboard`, `home`

**Special Patterns:**
- Blank `_` imports for connector registration in `cmd/paymux/connectors.go` and `pkg/framework`
- Capability interfaces beside core `Connector` (`Refunder`, `SubscriptionManager`, …)
- Job kind string constants (e.g. `provider_event.process`, `webhook.deliver`)
- Route scope map keys as `"METHOD /path"` in `httpapi.RouteScopes`
- Embed: `//go:embed` in `web/`, `docs/`, `cmd/paymux-home/`, `internal/migrations/`

## Where to Add New Code

**New Feature (domain):**
- Primary code: `internal/<feature>/` (service + handlers if needed)
- Persistence: SQL and queries only in `internal/store/`; migrations under `internal/migrations/{sqlite,postgres}/`
- Wire-up: Register in `pkg/hub/paymux.go` (construct service, register jobs/routes)
- Tests: `internal/<feature>/*_test.go`; store tests next to store methods
- Docs: `docs/` + OpenAPI if public API changes

**New Payment Connector:**
- Implementation: `connectors/<name>/` importing only stdlib + `pkg/...`
- Register: `connector.Register` in `init()`; blank-import from `cmd/paymux/connectors.go` and `pkg/framework/framework.go`
- Types/helpers: Prefer `pkg/connector` / `pkg/connector/connectortest`
- Tests: Conformance + sandbox tests in the connector package; optional remote sample in `examples/remote-connector/`
- Docs: Update `docs/connectors.md` and `docs/capabilities.md`

**New /v1 API Route:**
- Definition/handler: `internal/httpapi/` (add file or extend existing resource file)
- Scope entry: `RouteScopes` in `httpapi.go` (keep OpenAPI `x-required-scope` in sync)
- Domain logic: Call into `internal/core` or the owning service package — do not put SQL in httpapi
- Tests: `internal/httpapi/*_test.go` + OpenAPI snapshot/CI checks

**New Dashboard Screen:**
- Server: Handlers/templates under `internal/dashboard/` and `web/templates/` as needed
- React: `frontend/dashboard/src/` — extend adapter contract (`adapter.ts`); keep classic Go fallback
- Shared UI: `frontend/components/ui/` via shadcn add
- E2E: `frontend/dashboard/e2e/`

**New CLI Command:**
- Definition: `internal/cli/` (dispatch in `cli.go`, implementation in sibling file)
- Entry: Already reachable via `cmd/paymux` → `cli.Run`
- Tests: `internal/cli/*_test.go`

**Hooks / Custom Binary:**
- Operator code: Separate module calling `pkg/framework.Main` or `framework.OnSetup` in `init()`
- Reference: `examples/framework/`, `docs/extending.md`
- Do not put operator business logic into `internal/` of this repo unless contributing upstream

**Utilities:**
- Shared, connector-safe helpers: `pkg/` (or extend `pkg/connector`)
- Hub-only helpers: `internal/<pkg>/` (e.g. `ids`, `logctx`, `clientip`, `redact`)
- Never put SQL outside `internal/store`

## Special Directories

**internal/store/**
- Purpose: Exclusive SQL boundary
- Source: Hand-written Go + dialect helpers; migrations applied at runtime
- Committed: Yes

**internal/migrations/**
- Purpose: Schema evolution for SQLite and Postgres
- Source: Author-written SQL embedded via Go
- Committed: Yes — generate/apply via hub `migrate`, not ORM codegen

**web/static/dashboard/** and **cmd/paymux-home/dist/**
- Purpose: Built frontend assets for embed
- Source: `make frontend` / `make frontend-home` (Bun Vite)
- Committed: Dist placeholders (`.keep`); full build artifacts produced in CI/local build — treat as generated

**frontend/node_modules/**
- Purpose: JS dependencies
- Source: `bun install --cwd frontend`
- Committed: No

**connectors/*/testdata/**
- Purpose: Fixture payloads and fuzz corpora for gateway parsers
- Source: Captured/sanitized provider samples
- Committed: Yes

**paymux-thai/**
- Purpose: Local related tree / workspace companion (not part of core hub package graph for connectors)
- Source: Separate content under the repo workspace
- Committed: Present in workspace; treat as out-of-band unless explicitly editing it

**.planning/**
- Purpose: GSD planning artifacts (codebase maps, phases)
- Source: Generated/updated by mapping and planning workflows
- Committed: Per project practice

**bin/** (build output)
- Purpose: Compiled `paymux` / `paymux-home` binaries from Makefile
- Source: `make build`
- Committed: No (build artifact)

---

*Structure analysis: 2026-12-06*
*Update when directory structure changes*
