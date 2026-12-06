# Coding Conventions

**Analysis Date:** 2026-12-06

## Naming Patterns

**Files:**
- Go: short, lowercase package directories (`internal/core`, `pkg/connector`); file names are lowercase with optional underscores (`httpclient.go`, `callrecord.go`)
- Go tests: `*_test.go` colocated with the package; fuzz files are `fuzz_test.go`
- Connector packages live under `connectors/<provider>/` (e.g. `connectors/whop/`, `connectors/payu/`)
- Frontend TS/TSX: kebab-case module files (`section-tabs.tsx`, `theme-derive.ts`, `app-frame.tsx`)
- Frontend unit tests: `*.test.ts` / `*.test.tsx` beside source under `frontend/dashboard/src/`
- Frontend home unit tests: `*.spec.ts` under `frontend/home/src/`
- Playwright E2E: `*.spec.ts` in `frontend/dashboard/e2e/` and `frontend/home/tests/`
- Fixtures: `testdata/` directories next to the package that uses them

**Functions:**
- Go: exported `PascalCase`, unexported `camelCase`; test helpers call `t.Helper()`
- Go tests: `TestThingDoesSomething` with descriptive prose in the name (e.g. `TestRegistrationRetryGetsAFreshMandateReference`)
- TypeScript: `camelCase` for functions; React components `PascalCase`
- Event/UI handlers: plain verbs (`submit`, `copy`) or descriptive test-local helpers (`login`, `openTabs`)

**Variables:**
- Go: short idiomatic names (`db`, `ctx`, `err`, `t`); longer names for domain clarity (`providerRef`, `mandateReqs`)
- Constants: `PascalCase` for exported (`ValidConfig`), `camelCase`/`Mixed` for unexported package constants; env vars and CI flags are `UPPER_SNAKE` (`PAYMUX_TEST_POSTGRES_URL`, `PAYMUX_REQUIRE_PG`)
- Money amounts: integer minor units (`int64`), never floating point in domain code

**Types:**
- Go structs/interfaces: `PascalCase`, no `I` prefix (`Error`, `Router`, `ViewNode`)
- Sentinel errors: `Err` prefix (`ErrNotFound`, `ErrRejected`, `ErrInvalidState`)
- Typed errors: structs implementing `error` when payload matters (`ErrNotRefundable`, `ErrRateLimited`, `core.Error`)
- TypeScript: `PascalCase` for types/interfaces (`ViewNode`, `DashboardPage`); prefer `type` aliases for object shapes

## Code Style

**Formatting:**
- Go: `gofmt` only (enforced in `scripts/ci.sh` / `make fmt`); tabs for indentation
- TypeScript/React: Prettier is a dependency (`frontend/package.json`) but no committed Prettier config; match surrounding file style (2-space indent, double quotes observed in Vitest/Playwright sources)
- Line length: no hard limit; prefer readable wrapped argument lists over ultra-long lines

**Linting:**
- Go: `go vet ./...`, `staticcheck` (pinned in `scripts/ci.sh`), `govulncheck`
- Architecture seams: `internal/seams` fails CI-relevant package tests when SQL leaks outside `internal/store`, connectors import non-`pkg/...`, settings bypass `internal/settings`, or `cmd/paymux/main.go` exceeds 25 code lines
- Frontend: TypeScript `strict: true` via `bun run --cwd frontend typecheck` (`tsc --noEmit` + `tsconfig.test.json`)
- No ESLint config in-repo; quality gate is typecheck + Vitest + Playwright
- Commit messages: `.githooks/commit-msg` and `scripts/ci.sh` reject `Co-Authored-By` / `Signed-Off-By` / `Generated-By` trailers (`AGENTS.md`)

**Run:**
```bash
make fmt          # gofmt -w .
make ci           # full local gate (scripts/ci.sh)
bun run --cwd frontend typecheck
```

## Import Organization

**Order (Go):**
1. Standard library
2. Blank line
3. Third-party modules
4. Blank line
5. Internal modules (`github.com/velixio/paymux/...`)

**Grouping:**
- Blank line between stdlib / external / module groups (gofmt-compatible)
- Blank imports only for side-effect drivers (e.g. `_ "github.com/jackc/pgx/v5/stdlib"` in storetest)

**Path aliases (frontend):**
- `@/*` → `frontend/*` (`frontend/tsconfig.json`, `frontend/vitest.config.ts`)
- Prefer `@/` for shared `components/` and `lib/`; relative imports for same-package siblings

**Module boundaries:**
- Public SDK surface: `pkg/` (`pkg/connector`, `pkg/hub`, `pkg/framework`, `pkg/jsvm`)
- Private hub logic: `internal/`
- Connectors: `connectors/` — import only `pkg/...` and stdlib (enforced by seams)
- All SQL / DB drivers: only `internal/store` (pgx + modernc.org/sqlite directly — no usql middle layer)

## Error Handling

**Patterns:**
- Return `error`; wrap with `fmt.Errorf("...: %w", err)` when adding context
- Match with `errors.Is` / `errors.As` at API and dashboard boundaries
- Domain layer: wrap store/not-found into `core.Error` with a sentinel `Kind` (`internal/core/core.go`)
- Connectors: classify provider failures into `pkg/connector` sentinels (`ErrNotFound`, `ErrTemporary`, `ErrRejected`, …) — never leak secrets into messages
- HTTP/API: map domain/connector errors to status codes; redact and bound provider messages before responding

**Error Types:**
- Throw/return on invalid input, missing rows, state machine violations, provider rejection
- Treat webhooks as hints: verify signature, then fetch and match strictly; do not trust list filters alone
- Log (redacted) at service/handler boundaries; do not log credentials, PII, or raw card/UPI data

## Logging

**Framework:**
- `log/slog` with JSON handler from `internal/logging.New`
- Automatic redaction of secret-looking keys and PII patterns (`internal/redact`)

**Patterns:**
- Structured attrs; secret key suffixes (`secret`, `token`, `api_key`, …) become `[REDACTED]`
- Discard logger in tests: `slog.New(slog.DiscardHandler)` via storetest helpers
- Never put credentials or customer PII in log fields, fixtures, or error strings that escape the process

## Comments

**When to Comment:**
- Package comments on every package (`// Package core is the payments domain service…`)
- Explain *why* for money, security, and race rules; avoid narrating obvious code
- Document sentinel error meaning near the `var Err…` declaration

**JSDoc/TSDoc:**
- Short JSDoc on non-obvious exported TS types/fields (`/** The page shows a one-time secret… */` in `frontend/dashboard/src/adapter.ts`)
- Not required for every function; prefer clear names

**TODO Comments:**
- Rare; prefer tracking work in specs under `docs/superpowers/` or issues
- Do not leave TODOs that weaken money-path or security behavior

## Function Design

**Size:**
- Prefer focused functions; extract helpers with `t.Helper()` in tests
- Keep `cmd/paymux/main.go` thin (≤25 code lines — seams rule)

**Parameters:**
- Lead with `context.Context` in Go APIs
- Pass `store.DB` / `store.Tx` / `store.Queryer` explicitly; do not hide global DB handles
- Amounts as `int64` minor units; currencies as strings

**Return Values:**
- Explicit `(T, error)` in Go; early return on errors (`t.Fatal` / `t.Fatalf` in tests)
- Domain methods commit state + ledger + events + jobs in **one** transaction (transactional outbox)

## Module Design

**Exports:**
- Go: export only the public API of the package; use `package foo_test` black-box tests when testing the exported surface; use `package foo` for white-box / internal helpers (`*_internal_test.go` pattern exists)
- TypeScript: named exports preferred; keep page adapters and runtime hooks in dedicated modules

**Barrel Files:**
- Not a dominant pattern; import concrete files/packages
- Merchant SDKs are separate modules: `sdk/go`, `sdk/js`

**Money / security conventions (non-negotiable):**
- Integer minor units; rounding via `internal/tax` big.Int helpers
- Idempotent retries for requests, jobs, and webhooks
- Org/app/mode scoping on every store query; IDOR is a review failure
- Dashboard handlers go through `authed(<action>)`; state-changing routes check CSRF
- Frontend: no `dangerouslySetInnerHTML` with server data; pages usable at 360px and keyboard-only

---

*Convention analysis: 2026-12-06*
*Update when patterns change*
