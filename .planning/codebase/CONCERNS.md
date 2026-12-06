# Codebase Concerns

**Analysis Date:** 2026-12-06

## Tech Debt

**Incomplete Paymux → xPay rebrand:**
- Issue: Product-facing copy and paths mix brands. The GitHub remote is `xpopit/xpay`, the checkout folder and workspace use `xPay`, and the home UI titles say "xPay", but the Go module, binaries, env vars, Docker tags, and root README remain Paymux/`paymux`.
- Files: `go.mod` (`module github.com/velixio/paymux`), `cmd/paymux/`, `cmd/paymux-home/`, `Makefile` (`bin/paymux`, `paymux:` image tags), `.env.example` (`PAYMUX_*`), `README.md` (still titled Paymux, badges/links to `velixio/paymux`), `frontend/home/src/main.tsx` (xPay logo/title + links to `github.com/velixio/paymux`), `docs/README.md` (xPay) vs root `README.md` (Paymux), `web/themes/default/theme.json` (xPay)
- Why: Fork/rename in progress; upstream identity (`velixio/paymux`) still drives releases and module path
- Impact: Confusing onboarding, broken mental model for env vars (`PAYMUX_*` vs folder `xPay`), dual remotes (`origin` → xpay, `paymux` → velixio/paymux), docs and UI disagree on product name
- Fix approach: Decide canonical name; either alias `XPAY_*` → `PAYMUX_*` with a deprecation window, or migrate module path/binaries/docs in a single coordinated PR; update home links and badges to `xpopit/xpay` when that is the ship target

**Nested `paymux-thai` gitlink without `.gitmodules`:**
- Issue: `paymux-thai` is a git submodule pointer (`160000` → `f49ed7b…`) that checks out ~521MB of a near-full Paymux tree (including PromptPay), but the parent repo has no `.gitmodules`
- Files: `paymux-thai/` (gitlink), missing `.gitmodules`, `paymux-thai/connectors/promptpay/`, `paymux-thai/pkg/hub/promptpay_test.go`
- Why: Thai/PromptPay work was staged as a nested checkout of upstream rather than a proper submodule or in-tree connector package
- Impact: Fresh clones do not populate `paymux-thai` reliably; agents and tools scan a second copy of the codebase; PromptPay lives only under the nested tree, not `connectors/`
- Fix approach: Add a proper `.gitmodules` entry, or promote PromptPay into `connectors/promptpay` and remove/replace the nested tree with a documented optional dependency

**Single-org hardcoded retention and dashboard org checks:**
- Issue: Housekeeping and purge paths resolve settings against `store.DefaultOrgID` with explicit `TODO(spec): one org today`; dashboard org scoping was historically dead for session actors
- Files: `pkg/hub/eventpurge.go`, `pkg/hub/dblogs.go`, `internal/dashboard/dashboard.go` (actor/org), `docs/security-audit.md` (H-12), `docs/security-remediation-plan.md` (H-12 wave)
- Why: Product intentionally ships one org first
- Impact: Multi-tenant/org work will silently mis-scope retention and authz if started without finishing H-12; event/log purge is not per-org
- Fix approach: Do not add multi-org features until `session.actor()` sets `OrgID` and every dashboard load path checks org membership; make purge/retention resolve the real org id

**Stub `refund.submit` registration in `core`:**
- Issue: `core.RegisterJobs` registers `refund.submit` as a no-op (`return nil`) with a `TODO(connector lane)` comment; the real handler is `checkout.SubmitRefund`, registered later and overwriting the stub
- Files: `internal/core/refunds.go`, `internal/checkout/jobs.go` (`q.Register(core.JobRefundSubmit, s.SubmitRefund)`), wiring in `pkg/hub/paymux.go`
- Why: Core owns the job kind/enqueue; checkout owns connector I/O
- Impact: Any bootstrap that calls `core.RegisterJobs` without checkout's `Register` marks refund jobs done without contacting the provider; tests that only register the stub can hide wiring mistakes
- Fix approach: Remove the stub registration; leave the constant in `core` and require checkout (or a dedicated refunds package) to register the only handler; fail startup if `refund.submit` is unregistered

**Generated remote connector combo matrix:**
- Issue: `connectors/remote/combos_gen.go` is ~11k lines of generated capability combinations
- Files: `connectors/remote/combos_gen.go`, generator under `scripts/` / remote package tooling
- Why: Exhaustive capability matrix for the HTTP remote connector
- Impact: Noisy diffs, slow grep/review, high cognitive load when touching remote contracts
- Fix approach: Keep generation in CI; avoid hand-edits; consider splitting or compressing generated tables if regeneration becomes a bottleneck

## Known Bugs

**Paddle connector never sandbox-verified:**
- Symptoms: Connector claims refunds/disputes/subscriptions from docs; live money behaviour for failed attempts, taxed partial refunds, and non-ISO minor-unit currencies (HUF, TWD, COP) is unknown
- Trigger: Enabling a Paddle account and taking real/sandbox payments
- Files: `connectors/paddle/paddle.go`, `connectors/paddle/disputes.go`, `connectors/paddle/subscriptions.go`, `docs/provider-verification.md`, root `README.md` (Paddle 🟡)
- Workaround: Prefer Stripe/Razorpay/Cashfree/Whop for production; treat Paddle as experimental
- Root cause: Built from Paddle Billing documentation only (`TODO(spec)` in package comment)
- Blocked by: Paddle sandbox credentials and verification checklist in `docs/provider-verification.md`

**PayU return path and mandate/chargeback APIs incompletely exercised:**
- Symptoms: Sandbox run settled PayU via status poll, not return/webhook; mandate hash formulas and chargeback APIs are documentation-only
- Trigger: PayU checkout return failures, recurring mandate setup, or chargebacks entered only in PayU's dashboard
- Files: `connectors/payu/webhook_mandate.go`, `connectors/payu/mandate.go`, `connectors/payu/chargebacks.go`, `docs/provider-verification.md` (sandbox run notes)
- Workaround: Hub poll-by-reference can settle payments; disputes may need manual dashboard entry
- Root cause: PayU simulator/redirect quirks on localhost; sandbox account lacks mandate/chargeback fixtures
- Blocked by: PayU merchant flags + public hub URL for return/webhook verification

**Whop dispute evidence / failed-renewal shapes unverified:**
- Symptoms: Dispute and renewal-failure handling may mis-map statuses when real Whop events differ from docs
- Trigger: Whop chargebacks or declined renewal cards
- Files: `connectors/whop/disputes.go`, `connectors/whop/subscriptions.go`, `connectors/whop/whop.go`, `docs/provider-verification.md`
- Workaround: Manual dispute entry in the dashboard where automatic sync is incomplete
- Root cause: Sandbox lacked dispute fixtures; renewal failure shape marked `TODO(spec)`
- Blocked by: Whop sandbox dispute/renewal scenarios

**Zoho refunds and UPI AutoPay still pending live verification:**
- Symptoms: README marks Zoho refunds and UPI AutoPay as 🟡; payments verified, follow-on money paths not
- Trigger: Zoho refunds or recurring UPI AutoPay in production
- Files: `connectors/zoho/`, root `README.md` gateway table, `docs/provider-verification.md`
- Workaround: Use another INR provider (Razorpay/Cashfree/PayU) for refund-heavy or mandate flows
- Root cause: Sandbox coverage stopped at payment success
- Blocked by: Zoho sandbox refund/AutoPay enablement

## Security Considerations

**Outbound private-webhook bypass still allowed in production:**
- Risk: Setting `PAYMUX_ALLOW_PRIVATE_WEBHOOKS=true` in production opens SSRF-class delivery to private IPs for app webhooks and JS hook `fetch`
- Files: `internal/config/config.go` (parses flag with no env restriction), `pkg/hub/js.go` (`GuardedClient(a.cfg.AllowPrivateWebhooks, …)`), `docs/security-audit.md` (H-10)
- Current mitigation: Default `false`; outbound client still uses guarded networking when false
- Recommendations: Refuse the flag when `PAYMUX_ENV=production`, or require an explicit second confirm flag and loud startup warning; document never to enable on internet-facing hubs

**Default trusted proxies include all private ranges:**
- Risk: Behind Docker published ports, forged `X-Forwarded-For` can spoof client IP for rate limits, audit, and risk signals
- Files: `internal/config/config.go` (`localNetworks` / `TrustedProxies` defaults), `internal/config/config_test.go`, `docs/security-audit.md` (H-4)
- Current mitigation: Operators can set `PAYMUX_TRUSTED_PROXIES`; `0.0.0.0/0` is rejected
- Recommendations: Default to empty/loopback-only in production; require explicit proxy CIDRs in the runbook install path

**PostgreSQL TLS warn-only:**
- Risk: `sslmode=require` (and weaker) still accepted for non-loopback hosts; MITM possible without `verify-full`
- Files: `internal/config/config.go`, `internal/config/pgtls_test.go`, `docs/runbook.md`, `docs/security-audit.md` (H-9)
- Current mitigation: Startup warning recommending `verify-full`
- Recommendations: Fail closed in production for non-loopback DB URLs unless `verify-ca`/`verify-full` is set

**Gitleaks full-history scan + fingerprint ignore list:**
- Risk: CI `secrets` job scans entire git history (`fetch-depth: 0`); `.gitleaksignore` entries are commit:file:rule:line fingerprints. History rewrite, rebase, or moving fixture lines can fail CI or require ignore churn. Real secrets once committed stay in history forever until purged
- Files: `.github/workflows/ci.yml` (`secrets` job), `.gitleaksignore`, `docs/security-remediation-plan.md` (H-16 status)
- Current mitigation: Reviewed fixture false positives documented with reasons; anything new fails the gate
- Recommendations: Never commit real credentials even in "temporary" fixtures; when adding fixtures, use clearly fake values and update `.gitleaksignore` with a reason; treat history rewrite as a coordinated release (affects fingerprints and submodule pointers)

**Master key and sealed secrets operational risk:**
- Risk: Losing `PAYMUX_MASTER_KEY` loses access to sealed credentials (provider keys, webhook secrets, PKCS#12, idempotency response blobs)
- Files: `.env.example`, `internal/store/sealed.go`, `internal/secrets/`, `docs/runbook.md`
- Current mitigation: Rotation via `PAYMUX_MASTER_KEY_OLD` / `_FILE`; secrets sealed at rest
- Recommendations: Backup master key offline before any production deploy; rehearse rotation from the runbook; never commit `.env`

**gosec still absent from CI:**
- Risk: Static Go security findings (e.g. weak crypto misuse, unchecked errors on sensitive paths) rely on review + govulncheck only
- Files: `.github/workflows/ci.yml`, `docs/security-remediation-plan.md` (H-16: "gosec is not added")
- Current mitigation: `govulncheck`, pinned Actions SHAs, `persist-credentials: false`, Dependabot
- Recommendations: Add gosec with an allowlist for known false positives, same pattern as gitleaks

**Product is explicitly beta for live money:**
- Risk: Operators may treat the README feature table as production-ready across all gateways
- Files: `README.md` (status: beta), `docs/provider-verification.md`, `docs/security-audit.md`, `docs/security-review.md`
- Current mitigation: Verification checklist and audit/remediation docs; many audit items fixed
- Recommendations: Before live traffic, run the per-provider checklist and keep unverified connectors disabled

## Performance Bottlenecks

**Designed capacity ~20 payment creates/sec:**
- Problem: Load-test target and marketing sizing are `POST /v1/payments` at 20 req/s with p99 &lt; 100 ms
- Files: `docs/performance.md`, `pkg/hub/loadtest_test.go`, root `README.md`
- Measurement: On reference hardware, SQLite p99 ≈ 7.8 ms and PostgreSQL p99 ≈ 21 ms at 20 req/s; RSS after 10k payments ≈ 45–48 MB (under 150 MB target)
- Cause: Latency dominated by DB round trips (~16 queries historically per create; settings cache removed ~6)
- Improvement path: Cache app-row reads, batch write-transaction reads (called out as "not done" in `docs/performance.md`); do not assume horizontal scale without multi-instance job/lease work

**Settings cache TTL across processes:**
- Problem: Policy cache TTL is 3 s; a second process (CLI or another node on shared Postgres) can see stale routing/TTL for up to that window
- Files: `docs/performance.md`, settings service cache (`settings.DefaultCacheTTL`)
- Measurement: Documented 3 s visibility lag for cross-process changes
- Cause: In-process cache invalidated only on local writes
- Improvement path: Accept for single-node; for multi-node, add version/pubsub invalidation or shorten TTL for routing-critical keys

**Large dashboard and subscription packages:**
- Problem: Hot modules are large (dashboard payments UI ~1.4k lines, renewals/notify ~900 lines each), which slows review and raises regression cost
- Files: `internal/dashboard/payments.go`, `internal/subscriptions/renewals.go`, `internal/subscriptions/notify.go`, `internal/checkout/checkout_test.go`
- Measurement: Not a runtime bottleneck; development/merge bottleneck
- Cause: Feature accretion in few packages
- Improvement path: Split by concern (timeline, alerts, list filters) when touching those areas; keep tests co-located

## Fragile Areas

**Provider webhook → re-fetch → ledger apply pipeline:**
- Why fragile: Money state changes only after connector fetch + ownership checks; each provider has different id/reference fields and signature rules
- Files: `internal/inbound/`, `internal/checkout/`, `internal/reconcile/`, `connectors/*/webhook*.go`, `docs/provider-verification.md`
- Common failures: Accepting a foreign payment id, booking renewals without amounts, mismatched minor units, unsigned PayU notice types
- Safe modification: Treat webhooks as hints only; add regression tests with real sandbox fixtures; tick the matching `TODO(spec)` in `docs/provider-verification.md` when verifying
- Test coverage: Strong unit/fake coverage; live sandbox gaps listed in provider-verification (PayU return, Paddle entirely, Zoho refunds/AutoPay, several dispute paths)

**Job handler registration order:**
- Why fragile: Multiple packages call `q.Register` for overlapping kinds; last registration wins
- Files: `pkg/hub/paymux.go`, `internal/core/refunds.go`, `internal/checkout/jobs.go`, `internal/payouts/payouts.go`, `internal/subscriptions/renewals.go`
- Common failures: Tests registering stub handlers that never call connectors; production wiring omitting a package's `RegisterJobs`
- Safe modification: Assert required job kinds at hub start; avoid no-op placeholders
- Test coverage: Flow tests in `pkg/hub/` and checkout tests exercise refunds when fully wired; isolated package tests often stub

**Dev worktree layout (backend vs modules):**
- Why fragile: Sibling worktrees `xPay-backend` and `xPay-modules` both focus on `internal/` (+ `sdk/` for modules), so parallel edits collide on merge
- Files: `scripts/worktrees.sh`, `docs/dev-worktrees.md`, `xpay.dev.code-workspace`
- Common failures: Divergent `wt/backend` and `wt/modules` branches editing the same packages; `node_modules`/`bin/` not shared so builds look "broken" after switching trees
- Safe modification: Assign non-overlapping paths per slot; merge frequently into `main`; run `bun install` / `make build` inside the active worktree; keep `.env`/`data/` on a shared machine path as documented
- Test coverage: Not applicable (process risk)

**Money minor-unit conversions (ISO vs Stripe/Paddle):**
- Why fragile: Hub stores ISO-4217 minor units; Stripe (and potentially Paddle) disagree for ISK/UGX/MGA/HUF/TWD/three-decimal currencies
- Files: `pkg/connector/money/money.go`, `connectors/stripe/amounts.go`, `connectors/paddle/paddle.go` (`TODO(spec)`), connector fuzz tests
- Common failures: Off-by-100 amounts, rejected charges, settlement mismatches
- Safe modification: Convert only inside the connector; never invent exponents outside `money.Exponent`; add fixtures when enabling a new currency
- Test coverage: Stripe amount/fuzz tests exist; Paddle currency edge cases still `TODO(spec)`

**CI aggregator status check names:**
- Why fragile: Branch protection requires jobs named `ci` and `public-browser`; renaming breaks merges silently
- Files: `.github/workflows/ci.yml`, `docs/testing.md`
- Common failures: Adding a gate job without listing it in `ci` `needs`; renaming required checks
- Safe modification: Extend `needs` when adding jobs; never rename `ci` / `public-browser` without updating branch protection the same day
- Test coverage: `docs/workflows_test.go` pins workflow conventions

## Scaling Limits

**Single-binary, single-writer SQLite default:**
- Current capacity: Load-tested ~20 payment creates/sec; bulk create ~550–570/s in the harness
- Limit: SQLite single-writer and in-process job queue; multi-instance on one SQLite file is unsafe
- Symptoms at limit: Rising p99, locked DB errors, job backlog
- Scaling path: Move to PostgreSQL (`PAYMUX_DATABASE_URL=postgres://…`); revisit multi-instance job leasing before running multiple hubs against one DB

**Per-provider API rate limits (connector-declared):**
- Current capacity: e.g. Zoho 1/s, Whop 2/s, Paddle 3/s, Cashfree/PayU 10/s, Stripe/Razorpay 20/s (see capability matrix)
- Limit: Provider throttles dominate under burst checkout/reconcile
- Symptoms at limit: Provider 429s, delayed webhooks, reconcile lag
- Scaling path: Respect connector rate limit metadata; shard traffic across provider accounts; tune reconcile windows

**Frontend coverage gate aspirational at 100%:**
- Current capacity: Measured frontend unit statement coverage ≈ 34.6%; Go cross-package ≈ 85% (`docs/coverage-status.md`, 18 Oct 2026 snapshot)
- Limit: `bun run --cwd frontend coverage:*` commands enforce 100% and currently fail that bar
- Symptoms at limit: Coverage scripts exit nonzero; not the same as CI `scripts/ci.sh` race/smoke gate
- Scaling path: Treat 100% as a long-term goal; use `PAYMUX_COVERAGE_MIN=0` for baselines; prioritize money-path and dashboard action tests

## Dependencies at Risk

**Go module path still `github.com/velixio/paymux` while remotes include `xpopit/xpay`:**
- Risk: Import path, release artifacts, and install scripts diverge from the working remote; consumers of the Go SDK pin the old module path
- Impact: Confusing `go get`, broken badges, install.sh pointing at the wrong GitHub org if renamed carelessly
- Migration plan: Keep module path until a versioned rename with replace directives and release notes; update `install.sh` and SDK docs in the same release

**Dual git remotes (`origin` + `paymux`):**
- Risk: Accidental push to the wrong remote; cherry-picks from upstream `velixio/paymux` can reintroduce Paymux branding or conflict with xPay-only files (`scripts/worktrees.sh`, `paymux-thai`)
- Impact: Lost commits or divergent histories; submodule/gitlink drift
- Migration plan: Document which remote is canonical for releases; script sync; avoid force-push without coordinating gitleaks fingerprints

**JS SDK package name `@paymux-js/sdk`:**
- Risk: npm name remains Paymux-branded while the product is marketed as xPay
- Impact: Discoverability and brand mismatch for JS consumers
- Migration plan: Publish an aliased scoped package or rename with deprecation on npm when branding settles

## Missing Critical Features

**PromptPay / Thai bank notification path not in main `connectors/`:**
- Problem: PromptPay connector and Android notification bridge tests live under nested `paymux-thai`, not the primary connector set
- Current workaround: Work inside `paymux-thai` or copy patches by hand
- Blocks: First-class Thai QR / slip verification in the main hub binary without the nested tree
- Implementation complexity: Medium (promote connector + hub wiring + docs; fix submodule story)

**Multi-org / multi-tenant dashboard:**
- Problem: Org checks and per-org retention are incomplete by design
- Current workaround: One org per deployment
- Blocks: SaaS-style multi-tenant hosting of one hub for many merchants
- Implementation complexity: Large (authz, data scoping, settings, purge, H-12)

**Complete provider sandbox verification (V-1):**
- Problem: `docs/provider-verification.md` still has open checkboxes for ownership, idempotency, provider-made refunds, amounts, and several connector-specific items; Done-when in the remediation plan still requires V-1 for every connector
- Current workaround: Rely on fakes + partial sandbox runs (Oct 2026)
- Blocks: Confidence for live money on Paddle, Zoho refunds/AutoPay, PayU return/mandates, Whop disputes
- Implementation complexity: Medium per connector (credentials + fixture capture + code fixes)

## Test Coverage Gaps

**Live provider sandbox / money E2E:**
- What's not tested in CI: Real Stripe/Razorpay/… sandbox checkouts, webhooks over a public URL, renewals across a billing period, provider-dashboard refunds/disputes
- Risk: Documentation drift and connector bugs ship until a human runs `docs/provider-verification.md`
- Priority: High
- Difficulty to test: Needs secrets, public endpoint, and slow billing cycles; keep behind env-gated `sandbox_test.go`

**Frontend dashboard runtime coverage:**
- What's not tested: Large parts of dashboard bootstrap/render/actions; unit coverage ≈ 35% statements
- Risk: UI regressions in refunds, disputes, provider setup, and mode switching
- Priority: High
- Difficulty to test: Mixed Go-rendered HTML + React shell; browser suite exists but does not fold into Vitest %

**PostgreSQL-only paths on developer laptops:**
- What's not tested: Conditional PG behaviour when `PAYMUX_TEST_POSTGRES_URL` is unset locally (`docs/coverage-status.md` notes PG was unavailable for that snapshot)
- Risk: SQLite-passing changes fail in CI PG shards or production Postgres
- Priority: Medium
- Difficulty to test: Requires Docker Postgres (`make test-pg`) or a local instance

**Paddle / PayU mandate / Whop dispute connector edges:**
- What's not tested: Marked `TODO(spec)` paths and documentation-only dispute/mandate code
- Risk: Wrong money state or silent no-ops when those events first appear in production
- Priority: High for any merchant enabling those features
- Difficulty to test: Provider sandbox limitations; capture fixtures when available

**Refund job wiring without full hub bootstrap:**
- What's not tested consistently: That package-level tests do not rely on the `core` no-op `refund.submit` handler as "success"
- Risk: False confidence that refunds reach providers
- Priority: Medium
- Difficulty to test: Prefer checkout/hub integration tests (`internal/checkout`, `pkg/hub`) as the source of truth

---

*Concerns audit: 2026-12-06*
*Update as issues are fixed or new ones discovered*
