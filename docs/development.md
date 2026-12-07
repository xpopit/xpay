# Development

Building, testing and the architecture rules, and the public website.

## Development

```bash
make test       # SQLite
make test-pg    # Postgres (uses PAYMUX_TEST_POSTGRES_URL when something is listening on it, otherwise starts postgres:17 in Docker)
make e2e-full   # Browser and payment flows for xPay and the pinned PayMux Thai submodule
make ci         # gofmt, vet, API snapshot, capability matrix, staticcheck, govulncheck, both databases, cross builds, docker build
scripts/release.sh v1.2.3   # release archives with checksums (and a cosign signature if cosign is installed)
```

**Architecture rules, enforced by `internal/seams`:**

- All SQL lives in `internal/store`.
- Connectors import only `pkg/...`.
- `main.go` stays thin.
- Policy values are read through `internal/settings`.

**Parallel checkouts (SSH):** `make worktrees` creates sibling worktrees for frontend / backend / connectors / modules. See [dev-worktrees.md](dev-worktrees.md) and open `xpay.dev.code-workspace`.

## Full end-to-end tests

Initialize the pinned PayMux Thai submodule and run `make e2e-full` with Go, Bun, Python 3, and Docker. The runner tests the website and dashboard in Chromium against a local SQLite hub. It runs payment lifecycle smoke tests on SQLite and PostgreSQL 17 for both repositories. PayMux Thai adds browser coverage for PromptPay and runs its PromptPay integration test on both databases. To include synthetic slip OCR, set `PAYMUX_THAI_TEST_SLIP` to the absolute path of `paymux-thai/scripts/smoke/testdata/promptpay-synthetic.png`. This requires Tesseract with Thai and English language data.

The runner defaults to the `orbstack` Docker context. Set `E2E_DOCKER_CONTEXT` to select another local context. To reuse provisioned **test databases**, pass separate `XPAY_TEST_DATABASE_URL` and `THAI_TEST_DATABASE_URL` values. Each smoke test creates and drops a scratch schema and requires permission to do so. Real providers and Android devices are outside this run.

The runner prints a private temporary results directory containing `summary.tsv`, revisions, logs, Playwright JSON and retained failure traces. Test credentials are scrubbed from the text logs. Keep browser traces local since they can contain synthetic fixture credentials.

## Public website

The React marketing and developer-entry website (sources in [`frontend/home/`](../frontend/home), Go server in [`cmd/paymux-home/`](../cmd/paymux-home)) runs independently of the payment hub. Both frontends use TanStack Router and shadcn/ui; the dashboard also uses TanStack Query. They use Vite client builds, without TanStack Start, SSR or new APIs. The home site can deploy directly to a static host or use its separate Go serving binary.

```bash
bun install --cwd frontend --frozen-lockfile
make build-home
./bin/paymux-home -listen 127.0.0.1:8051
```

Routes: `/`, `/integrations`, `/docs`, `/self-hosting`; readiness: `/healthz`. Bind behind your TLS reverse proxy for public hosting. The payment hub continues to serve its own operational dashboard and API reference separately.

Frontend development: `bun run --cwd frontend dev:home` serves the public site; `bun run --cwd frontend dev` serves the dashboard with a proxy to the existing hub. See [`frontend/dashboard/README.md`](../frontend/dashboard/README.md) for the existing page/form adapter contract and development setup.
