# Technology Stack

**Analysis Date:** 2026-12-06

## Languages

**Primary:**
- Go 1.27.4 - Payment hub binary (`cmd/paymux`), public website binary (`cmd/paymux-home`), provider connectors (`connectors/`), internal packages (`internal/`), public SDK packages (`pkg/`, `sdk/go/`)
- TypeScript / React 19 - Dashboard and marketing/home frontends under `frontend/`

**Secondary:**
- JavaScript (ESM) - JS SDK build (`sdk/js/`), webhook receiver example (`examples/webhook-receiver-js/`), optional in-process JS hooks via Goja
- YAML - OpenAPI spec (`docs/openapi.yaml`), Litestream/deploy configs
- Shell - Build/CI/scripts (`Makefile`, `scripts/ci.sh`, `install.sh`)
- Markdown - Operator docs embedded/served from `docs/`

## Runtime

**Environment:**
- Go toolchain matching `go.mod` (`go 1.27.4`); production binaries built with `CGO_ENABLED=0` (static, no CGO)
- Bun 1.4.3 - Frontend package manager and build runner (`frontend/package.json` `packageManager`, CI `oven-sh/setup-bun`)
- Browser runtime for dashboard and public site assets (compiled/static; no Node required in production)
- Optional PostgreSQL 17 for tests/production scale-out (`Makefile` `test-pg`, CI Postgres service)

**Package Manager:**
- Go modules - `go.mod` / `go.sum` at repo root (`module github.com/velixio/paymux`)
- Bun 1.4.3 for `frontend/` - Lockfile: `frontend/bun.lock` present (install with `--frozen-lockfile`)
- Separate Go module for Go SDK: `sdk/go/go.mod` (`github.com/velixio/paymux/sdk/go`, `go 1.24.0`)
- npm publish path for JS SDK: `sdk/js/package.json` (`@paymux-js/sdk`, Node `>=20` engines for consumers)

## Frameworks

**Core:**
- Go `net/http` stdlib server - Hub HTTP API, dashboard, checkout, provider webhooks (`internal/server`, `internal/httpapi`, `internal/dashboard`)
- React 19.3 + Vite 8 - Browser UIs (`frontend/dashboard/`, `frontend/home/`)
- TanStack React Router 1.x + TanStack React Query 5.x - Client routing and data fetching
- Radix UI + Tailwind CSS 4 + class-variance-authority - Dashboard component styling (shadcn-style primitives)
- Connector SDK - `pkg/connector` registration API used by every provider package under `connectors/`

**Testing:**
- `go test` with `-race` - Primary backend suite (`Makefile` `test` / `test-pg`)
- Vitest 5 + Happy DOM + Testing Library - Frontend unit tests (`frontend/vitest.config.ts`)
- Playwright 1.64 - Browser E2E for home and dashboard (`frontend/playwright.*.config.ts`)
- Connector fuzz/conformance fixtures under each `connectors/*/testdata/`
- CI also runs `govulncheck`, `staticcheck`, gitleaks (`.github/workflows/ci.yml`)

**Build/Dev:**
- `Makefile` - `make build`, `make frontend`, `make docker`, `make ci`
- Vite 8 + `@vitejs/plugin-react` + `@tailwindcss/vite` - Frontend bundling
- TypeScript 7 - `bun run typecheck` before embedding assets
- Multi-stage Docker - `deploy/docker/Dockerfile` (Bun frontend stage → Go build → distroless runtime)
- Cosign-signed releases / GitHub Actions release workflow (`.github/workflows/release.yml`)

## Key Dependencies

**Critical:**
- `modernc.org/sqlite` v1.61 - Pure-Go SQLite (keeps CGO off; Litestream-compatible)
- `github.com/jackc/pgx/v5` v5.11 - Pure-Go PostgreSQL driver via `database/sql` adapter
- `golang.org/x/crypto` v0.58 - argon2id password hashing, PKCS#12 for invoice PDF signing
- `github.com/dop251/goja` - Pure-Go ECMAScript VM for optional JS hooks (`pkg/jsvm`)
- `github.com/go-pdf/fpdf` v0.9 - Deterministic GST invoice PDFs (`internal/invoice/render`)
- React / Vite / TanStack stack - Dashboard and docs-site UI (embedded into Go binaries at build)

**Infrastructure:**
- `go.yaml.in/yaml/v3` - OpenAPI YAML → `/docs` API reference (`internal/apidocs`)
- `rsc.io/qr` - E-invoice QR encoding (`internal/qrcode`)
- `golang.org/x/term` - Echo-free CLI password prompts (`internal/cli`)
- Custom Prometheus text registry - `internal/metrics` (no prometheus client dependency)
- OIDC + MCP OAuth - Implemented with Go stdlib only (`internal/oidc`, `internal/mcp`); no `golang.org/x/oauth2` / JOSE modules

## Configuration

**Environment:**
- Dotenv via `PAYMUX_ENV_FILE` (default `.env`); process env wins over file
- Templates: `.env.example` (dev), `.env.test.example` (test fixture overrides; `.env.test` gitignored)
- Critical vars: `PAYMUX_BASE_URL`, `PAYMUX_LISTEN`, `PAYMUX_DATA_DIR`, `PAYMUX_DATABASE_URL` (sqlite:// or postgres://), exactly one of `PAYMUX_MASTER_KEY` / `PAYMUX_MASTER_KEY_FILE`
- Optional: SMTP (`PAYMUX_SMTP_*`), OIDC (`PAYMUX_OIDC_*`), ops webhook (`PAYMUX_OPS_WEBHOOK_URL`), OTLP logs (`PAYMUX_OTLP_LOGS_*`), JS hooks (`PAYMUX_JS_HOOKS_*`), IP/VPN lookup (`PAYMUX_VPNAPI_KEY`, `PAYMUX_IP_LOOKUP_URL`)
- Authoritative bootstrap: `internal/config/config.go`; operator reference: `docs/configuration.md`

**Build:**
- `go.mod` / `go.sum` - Go module graph
- `frontend/package.json`, `frontend/bun.lock`, `frontend/*/vite.config.ts`, `frontend/tsconfig*.json`
- `deploy/docker/Dockerfile` + `Dockerfile.dockerignore`
- `deploy/Caddyfile`, `deploy/nginx/paymux.example.com.conf`, `deploy/paymux.service`, `deploy/litestream.yml`
- `docs/openapi.yaml` - Public API contract

## Platform Requirements

**Development:**
- macOS/Linux (primary; Windows possible with Go/Bun)
- Go 1.27.x matching `go.mod`, Bun 1.4.3+
- Optional Docker for PostgreSQL tests (`make test-pg` spins `postgres:17`)
- Copy `.env.example` → `.env`, set a real `PAYMUX_MASTER_KEY` (32-byte base64)
- `make build` or `make dev` (hub + public website); frontend hot-reload via `bun run --cwd frontend dev` / `dev:home`

**Production:**
- Single static Go binary (`bin/paymux`) with embedded dashboard assets; optional `bin/paymux-home` for public site
- Deploy as Docker image (`make docker` → distroless nonroot) or systemd unit (`deploy/paymux.service`) behind Caddy/nginx TLS
- SQLite under `PAYMUX_DATA_DIR` by default; PostgreSQL when scaling; Litestream for SQLite continuous backup to S3-compatible storage
- No Kubernetes/cluster requirement; sized for small-team self-hosting (see `docs/performance.md`)

---

*Stack analysis: 2026-12-06*
*Update after major dependency changes*
