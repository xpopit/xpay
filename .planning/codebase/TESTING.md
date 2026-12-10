# Testing Patterns

**Analysis Date:** 2026-12-06

## Test Framework

**Runner:**
- Go: `go test` with `-race` (Makefile `test` / `test-pg`, CI shards via `scripts/ci.sh test N/M`)
- Frontend unit: Vitest 5.x — config `frontend/vitest.config.ts`, environment `happy-dom`
- Frontend E2E: Playwright (`@playwright/test`) — `frontend/playwright.dashboard.config.ts`, `frontend/playwright.home.config.ts`
- JS SDK: `bun test` in `sdk/js`
- Optional examples: Python `unittest` (`examples/webhook-receiver`), Node `node --test` (`examples/webhook-receiver-js`)

**Assertion Library:**
- Go: standard `testing` with `t.Fatal` / `t.Fatalf` / `t.Errorf` / `t.Skip`
- Vitest / Playwright: built-in `expect`
- Testing Library: `@testing-library/react` for component unit tests

**Run Commands:**
```bash
make test                              # go test -race -timeout 30m ./... (SQLite)
make test-pg                           # same with Postgres (env URL or docker postgres:17)
make test-all                          # test + test-pg
make ci                                # full gate: scripts/ci.sh
bun run --cwd frontend test:frontend   # Vitest unit/contract suite
bun run --cwd frontend test:dashboard  # Playwright dashboard E2E
bun run --cwd frontend test:home       # Playwright public website E2E
bun run --cwd frontend coverage:frontend
bun run --cwd frontend coverage:go     # scripts/coverage-go.sh (default min 100%)
go test ./connectors/whop -run TestGoldenSignature   # single package/test
scripts/ci.sh test 1/3                 # race suite shard 1 of 3
```

## Test File Organization

**Location:**
- Go: colocated `*_test.go` next to production code (~600+ files across `internal/`, `pkg/`, `connectors/`, `cmd/`, `scripts/`, `docs/`)
- Frontend unit: `frontend/dashboard/src/**/*.test.{ts,tsx}`, `frontend/home/src/**/*.spec.{ts,tsx}`
- Dashboard E2E: `frontend/dashboard/e2e/*.spec.ts` (+ `global-setup.ts`, `fixtures.ts`)
- Home E2E: `frontend/home/tests/*.spec.ts`
- Vitest also includes `frontend/dashboard/e2e/*.test.ts` for non-browser helper tests
- Fixtures: package-local `testdata/` (JSON payloads, upgrade SQL, seam samples)

**Naming:**
- Go: `foo_test.go`, feature-focused names (`retry_test.go`, `renewals_test.go`); live provider: `real_*.go` / `sandbox_*.go`; fuzz: `fuzz_test.go`
- Vitest: `module.test.ts(x)` (dashboard), `module.spec.ts` (home)
- Playwright: `feature.spec.ts`

**Structure:**
```
internal/store/storetest/     # shared DB helpers
internal/fakeconn/            # in-memory connector for hub tests
connectors/whop/
  whop.go
  whop_test.go
  fuzz_test.go
  testdata/*.json
frontend/dashboard/src/
  status.ts
  status.test.ts
frontend/dashboard/e2e/
  workspace.spec.ts
  fixtures.ts
  global-setup.ts
frontend/home/tests/
  home.spec.ts
```

## Test Structure

**Suite Organization (Go):**
```go
func TestRegistrationRetryGetsAFreshMandateReference(t *testing.T) {
	storetest.EachMigrated(t, func(t *testing.T, db *store.DB) {
		e := newEnv(t, db, t0)
		// arrange → act → assert with t.Fatal / t.Errorf
		if got.Status != "incomplete" {
			t.Fatalf("sub = %+v", got)
		}
	})
}
```

**Suite Organization (Vitest):**
```typescript
import { afterEach, beforeEach, expect, test, vi } from "vitest";
import { cleanup, render, screen } from "@testing-library/react";

beforeEach(() => history.replaceState(null, "", "/dashboard/payments/pay_1"));
afterEach(cleanup);

test("a record page gets Details plus one tab per section", () => {
  render(<PageContent nodes={nodes} href="/dashboard/payments/pay_1" />);
  expect(screen.getAllByRole("tab").map((t) => t.textContent)).toEqual([
    "Details",
    "Attempts",
    "Ledger",
  ]);
});
```

**Suite Organization (Playwright):**
```typescript
import { expect, test, type Page } from "./fixtures";

test("login, overview shows revenue table…", async ({ page }) => {
  await login(page);
  await page.goto("/dashboard/overview");
  await expect(page.locator("#revenue-data")).toHaveAttribute("data-currency", "USD");
});
```

**Patterns:**
- Prefer `storetest.Each` / `EachMigrated` so money/store tests cover SQLite and Postgres
- Use `t.Run` subtests (`"sqlite"`, `"postgres"`) from storetest — do not invent a third DB helper
- Black-box: `package foo_test`; white-box: `package foo`
- No wall-clock / timing thresholds; inject a fake clock (CodeRabbit + CONTRIBUTING rule)
- No fixed ports in Go tests; Playwright ports come from env (`PAYMUX_E2E_PORT`, `HOME_TEST_PORT`) with defaults
- Dashboard E2E: `workers: 1`, `fullyParallel: false`, seeded throw-away SQLite via `globalSetup` (ignores developer `.env`)
- Home E2E: `fullyParallel: true`, starts `paymux-home` via Playwright `webServer`

## Mocking

**Framework:**
- Go: handwritten fakes (`internal/fakeconn`, connector-local `fake` structs, `httptest.Server`)
- Vitest: `vi.mock` / `vi.fn` for runtime/hooks
- Playwright: real Chromium against a real hub/home binary; no MSW layer

**Patterns:**
```go
// In-memory connector for checkout/inbound tests
st := &fakeconn.State{Name: "fake"}
// Script provider answers; never hit the network
```

```typescript
vi.mock("./runtime", async (original) => ({
  ...(await original<typeof import("./runtime")>()),
  useRuntime: () => ({ submit() {}, pending: false, /* … */ }),
}));
```

**What to Mock:**
- Provider HTTP (httptest + scripted `fake` / `fakeconn.State`)
- Clock / time for queues and expiry
- Auth hashing cost (default tiny in `testing.Testing()`; call `auth.UseProductionCost(t)` when testing real cost)
- Frontend runtime hooks that talk to the hub during unit tests

**What NOT to Mock:**
- `internal/store` SQL paths under test — use real SQLite/Postgres via storetest
- Signature/HMAC verification — use golden fixtures and known secrets (`whop_api_key_test`, sanitised payloads)
- Money state machines — exercise real `internal/core` / subscription services

## Fixtures and Factories

**Test Data:**
```go
func fixture(t *testing.T, name string) []byte {
	t.Helper()
	b, err := os.ReadFile("testdata/" + name + ".json")
	if err != nil {
		t.Fatal(err)
	}
	return b
}

var testConfig = json.RawMessage(`{"api_key":"whop_api_key_test","webhook_secret":"ws_test_known_secret"}`)
```

```typescript
// Playwright: unique X-Forwarded-For per test to avoid login rate limits
export const test = base.extend({
  extraHTTPHeaders: async ({}, use, testInfo) => {
    const hash = createHash("sha256").update(testInfo.testId).digest();
    await use({ "X-Forwarded-For": `198.18.${hash[0]}.${hash[1]}` });
  },
});
```

**Location:**
- `testdata/` next to the package
- Shared DB helpers: `internal/store/storetest/`
- Shared fake connector: `internal/fakeconn/`
- Connector test helpers: `pkg/connector/connectortest`
- Dashboard E2E credentials/seed: `frontend/dashboard/e2e/global-setup.ts` (`OWNER_EMAIL`, `OWNER_PASSWORD`)
- Placeholders only (redacted shapes / `example.com`) — never real secrets (`.gitleaksignore` documents reviewed false positives)

## Coverage

**Requirements:**
- Documented target: **100%** for Go cross-package statements and Vitest statements/branches/functions/lines (`docs/testing.md`, tool configs)
- Measured snapshot in `docs/coverage-status.md` shows the repo is **below** that target; do not weaken assertions or exclude production files to “pass”
- CI gate (`scripts/ci.sh`) runs the race suite and browser suites; the 100% coverage commands are separate developer/measurement tools
- Browser E2E results are **not** folded into Vitest coverage percentages

**Configuration:**
- Go: `scripts/coverage-go.sh` — `-coverpkg=./...`, atomic mode, default `PAYMUX_COVERAGE_MIN=100` (set `0` for baseline-only)
- Frontend: Vitest V8 coverage in `frontend/vitest.config.ts` with 100% thresholds; reports under `coverage/frontend/`
- Excludes from frontend metrics: `**/*.test.*`, `**/*.spec.*`

**View Coverage:**
```bash
bun run --cwd frontend coverage:go
# → coverage/go/coverage.out, functions.txt, index.html, summary.json

PAYMUX_COVERAGE_MIN=0 bun run --cwd frontend coverage:go   # measure without failing

bun run --cwd frontend coverage:frontend
# → coverage/frontend/ (html, lcov, json-summary)
```

## Test Types

**Unit Tests:**
- Pure helpers, redaction, money math, adapters, signature golden vectors
- Fast; mock network; may use SQLite-only when DB is incidental
- Examples: `frontend/dashboard/src/status.test.ts`, `pkg/connector/money/fuzz_test.go`, `connectors/whop` golden signature

**Integration / package tests:**
- Multi-package flows with `storetest.EachMigrated`, fakeconn, httptest
- Always dual-DB for store/money paths when using Each/EachMigrated
- Race detector required in CI (`-race`, 30m timeout)
- Sharded by package weight in `scripts/ci-shards.txt` (3 shards); new packages must appear in the shard map or `checks` fails

**E2E / browser:**
- Dashboard: seeded hub on temp SQLite (`bun run --cwd frontend test:dashboard`)
- Public website: built home + `go run ./cmd/paymux-home` (`test:home`)
- Smoke: `scripts/ci.sh smoke` / `scripts/smoke` against the real binary

**Fuzz:**
- `go test -fuzz` targets in connectors and `internal/tax`, `pkg/connector/money`; CI workflow `.github/workflows/fuzz.yml`

**Provider sandbox / real:**
- Conditional on credentials (`sandbox_*.go`, `real_*.go`); passing fakes ≠ live-provider proof (`docs/testing.md`)

## Common Patterns

**Async Testing (Vitest/Playwright):**
```typescript
test("selecting a tab records #tab-<slug>", async () => {
  render(<PageContent nodes={nodes} href="/dashboard/payments/pay_1" syncHash />);
  fireEvent.click(screen.getByRole("tab", { name: "Ledger" }));
  expect(location.hash).toBe("#tab-ledger");
});
```

**Error Testing (Go):**
```go
if !errors.Is(err, connector.ErrRejected) {
	t.Fatalf("got %v, want ErrRejected", err)
}
```

**Database helpers:**
```go
// Fresh DBs (own migrations):
storetest.Each(t, func(t *testing.T, db *store.DB) { /* … */ })

// Pre-migrated template copies (fast path for most tests):
storetest.EachMigrated(t, func(t *testing.T, db *store.DB) { /* … */ })

// Postgres required in CI:
// PAYMUX_TEST_POSTGRES_URL=… PAYMUX_REQUIRE_PG=1
```

**Performance conventions for tests:**
- Prefer template-migrated DBs (`EachMigrated`) over migrating every test
- Use smallest limit values that still prove the property; generous hang guards instead of speed assertions
- Auth argon2id uses tiny cost under `testing.Testing()` unless `UseProductionCost(t)`

**Snapshot Testing:**
- Not used for React trees; prefer explicit role/text assertions
- API surface: `go run ./scripts/apisnap -check` against `scripts/apisnap/pkg.txt`
- Capability docs: `go run ./scripts/capmatrix -check` vs `docs/capabilities.md`

**CI mapping (do not rename required checks):**
| Group | Command | Role |
|---|---|---|
| Static + frontend unit | `scripts/ci.sh checks` | gofmt, typecheck, vitest, vet, apisnap, capmatrix, staticcheck, govulncheck, shards |
| Race tests | `scripts/ci.sh test N/3` | SQLite+Postgres per shard |
| Browser | `scripts/ci.sh browser` / `website` | Playwright dashboard / home |
| Aggregator | job `ci` in `.github/workflows/ci.yml` | Required with `public-browser` |

---

*Testing analysis: 2026-12-06*
*Update when test patterns change*
