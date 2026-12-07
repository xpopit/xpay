# External Integrations

**Analysis Date:** 2026-12-06

## APIs & External Services

**Payment Processing:**
- Stripe - Checkout sessions, PaymentIntents, refunds, subscriptions, disputes, webhook configure
  - SDK/Client: First-party connector `connectors/stripe/` (REST over `deps.HTTP`, no Stripe Go SDK)
  - Auth: Provider account API keys / secrets sealed under `PAYMUX_MASTER_KEY` in DB
  - Endpoints used: `https://api.stripe.com`; webhook URL `https://<hub>/hooks/{provider_account_id}`

- Razorpay - Payments, refunds, INR subscriptions, disputes/webhooks
  - SDK/Client: `connectors/razorpay/` → `https://api.razorpay.com`
  - Auth: Key/secret in encrypted provider account config; optional `account_id` for webhook API
  - Checkout hosts: `api.razorpay.com`, `checkout.razorpay.com`

- Cashfree - Payments and refunds (PG API); notify URL per order
  - SDK/Client: `connectors/cashfree/` → `https://api.cashfree.com/pg` (sandbox: `https://sandbox.cashfree.com/pg`)
  - Auth: Client id/secret; webhook verification uses client secret by default
  - Browser SDK: `https://sdk.cashfree.com/js/v3/cashfree.js`

- PayU India - Form-post checkout, refunds, mandates/chargebacks (capability-dependent)
  - SDK/Client: `connectors/payu/` → live `https://secure.payu.in` / `https://info.payu.in`; test `https://test.payu.in`
  - Auth: Merchant key/salt in encrypted config
  - Chargeback portals: `bankportal.payu.in` / `chbuat.payu.in`

- Zoho Payments - Hosted/widget checkout, OAuth connect, refunds/UPI AutoPay (partial)
  - SDK/Client: `connectors/zoho/` → `https://payments.zoho.<dc>` / sandbox `paymentssandbox.zoho.<dc>`
  - Auth: OAuth client id/secret + refresh token (`connectors/zoho/oauth.go`); accounts host per DC
  - Widget: `https://static.zohocdn.com/zpay/zpay-js/v1/zpayments.js`

- Whop - Checkouts, refunds, memberships/subscriptions, disputes (partial)
  - SDK/Client: `connectors/whop/` → `https://api.whop.com/api/v1` (sandbox: `https://sandbox-api.whop.com/api/v1`)
  - Auth: API key in encrypted provider config

- Paddle Billing - Payments/refunds (built from docs; sandbox verification incomplete)
  - SDK/Client: `connectors/paddle/` → `https://api.paddle.com` / `https://sandbox-api.paddle.com`
  - Auth: API key + checkout URL in encrypted config

- Simulator - Local/test provider with no external network
  - SDK/Client: `connectors/simulator/`
  - Auth: N/A (in-process)

- Remote HTTP connector - Any custom gateway behind a signed HTTP service
  - SDK/Client: `connectors/remote/` with configurable `base_url` (HTTPS; SSRF guards)
  - Auth: Shared secret HMAC with the remote service

**Email/SMS:**
- SMTP (operator-configured) - Invoice and operational email
  - SDK/Client: `net/smtp` wrapper in `internal/notify/smtp.go` (STARTTLS required)
  - Auth: `PAYMUX_SMTP_HOST`, `PAYMUX_SMTP_PORT`, `PAYMUX_SMTP_USERNAME`, `PAYMUX_SMTP_PASSWORD`, `PAYMUX_SMTP_FROM`
  - Recipients: `PAYMUX_OPS_EMAILS` for operator alerts; unset host disables email

- Telegram Bot API - Operator alerts and optional sign-in approval PIN flow
  - SDK/Client: HTTPS to `https://api.telegram.org/bot{token}/...` via `internal/outbound/notifications.go`
  - Auth: Bot token + chat id in org notification settings (encrypted/stored; not env vars)
  - Templates: Hub-rendered message text (not Telegram bot templates)

**External APIs:**
- Frankfurter - Indicative FX rates for dashboard Overview conversion
  - Integration method: HTTP GET to `api.frankfurter.dev` (no API key; no Paymux data sent)
  - Auth: None; disable with org setting `fx_provider=off`
  - Rate limits: Fetched when stored rates are older than ~6 hours; hourly retry on failure

- vpnapi.io - Buyer IP VPN/proxy/Tor classification for fraud review rules
  - Integration method: REST lookup when payment succeeds
  - Auth: `PAYMUX_VPNAPI_KEY`; IPs cached ≤30 days; free plan ~1000/day
  - Rate limits: Over-limit falls back to echoip if configured

- echoip-compatible server - IP country/ASN fallback or primary without VPN detection
  - Integration method: `{PAYMUX_IP_LOOKUP_URL}/{ip}/json`
  - Auth: None (self-hosted or public echoip)

- Slack-compatible incoming webhook - Operator alert mirror
  - Integration method: POST JSON to `PAYMUX_OPS_WEBHOOK_URL`
  - Auth: URL secret; separate from app payment webhooks

## Data Storage

**Databases:**
- SQLite (default) - Primary ledger/store for single-node installs
  - Connection: `PAYMUX_DATABASE_URL=sqlite://...` or default file under `PAYMUX_DATA_DIR` (e.g. `./data/paymux.db`)
  - Client: `modernc.org/sqlite` via `database/sql` (`internal/store`)
  - Migrations: Go-managed under `internal/migrations/`

- PostgreSQL - Optional production scale-out / CI
  - Connection: `PAYMUX_DATABASE_URL=postgres://...` (prefer `sslmode=verify-full` off-box)
  - Client: `github.com/jackc/pgx/v5` stdlib adapter
  - Migrations: Same `internal/migrations/` path; tests via `PAYMUX_TEST_POSTGRES_URL` / `make test-pg`

**File Storage:**
- Local filesystem under `PAYMUX_DATA_DIR` - SQLite DB, custom themes, hooks dir, DSC/key material paths
- Litestream → S3-compatible object storage - Continuous SQLite replication (`deploy/litestream.yml`)
  - SDK/Client: External Litestream process (not linked into binary)
  - Auth: `LITESTREAM_ACCESS_KEY_ID` / `LITESTREAM_SECRET_ACCESS_KEY` (e.g. in `/etc/litestream.env`)
  - Buckets: Operator-defined (example `paymux-backups`); works with AWS S3, R2, B2, MinIO, Wasabi

**Caching:**
- In-process / per-provider-account KV via `connector.Deps.KV` - Short-lived connector caches (plans, tokens) with optional TTL
- No Redis/Memcached dependency detected

## Authentication & Identity

**Auth Provider:**
- Custom dashboard auth - Email/password + RFC 6238 TOTP 2FA
  - Implementation: `internal/auth` (argon2id m=64MiB,t=3), sessions + CSRF in `internal/dashboard` / store
  - Token storage: Server-side sessions (httpOnly cookies); secrets sealed with master key
  - Session management: Org settings `session_idle_hours`, `session_max_days`, `session_remember_days`
  - Dev only: `PAYMUX_DEV_SKIP_2FA=true` (rejected in production)

**OAuth Integrations:**
- OpenID Connect SSO - Dashboard single sign-on
  - Credentials: `PAYMUX_OIDC_ISSUER`, `PAYMUX_OIDC_CLIENT_ID`, `PAYMUX_OIDC_CLIENT_SECRET`
  - Scopes/behavior: Authorization code + PKCE; domain allowlist `PAYMUX_OIDC_ALLOWED_DOMAINS`; default role `PAYMUX_OIDC_DEFAULT_ROLE` (not admin)
  - Implementation: `internal/oidc` (stdlib only)

- Provider Connect (per connector) - Dashboard **Connect** for gateways implementing `OAuthConnector` (e.g. Zoho)
  - Credentials: Per-account OAuth client fields in encrypted provider config
  - Callback: Hub dashboard OAuth callback routes

- MCP OAuth 2.1 - AI clients connecting to `/mcp`
  - Credentials: Hub acts as its own authorization server (`internal/mcp`); consent scopes `read`/`logs`/`audit`/`payments`/`refunds`
  - Token storage: DB-backed grants/tokens with refresh rotation, IP allowlist, refund caps
  - Docs: `docs/mcp.md`

**API auth (apps):**
- App API keys for `/v1` JSON API - Issued in dashboard; live vs test mode separated
- Outbound app webhooks signed with Standard Webhooks (`whsec_...` secrets)

## Monitoring & Observability

**Error Tracking:**
- None as a SaaS product (no Sentry/Datadog APM dependency)
  - Operator alerts via dashboard Alert Center, SMTP, Telegram, and `PAYMUX_OPS_WEBHOOK_URL`

**Analytics:**
- Not detected for product telemetry inside the hub
  - Optional public README badge traffic (external) is unrelated to runtime

**Logs:**
- Structured stderr + durable DB log rows for dashboard Logs page
  - Levels: `PAYMUX_DB_LOG_LEVEL`, org settings `terminal_log_level` / `terminal_log_requests`
  - Optional ship: OpenTelemetry OTLP/HTTP JSON via `PAYMUX_OTLP_LOGS_ENDPOINT` + `PAYMUX_OTLP_LOGS_HEADERS`
- Metrics: Prometheus text exposition on internal listener (`PAYMUX_INTERNAL_LISTEN`, default `127.0.0.1:9100`) via `internal/metrics` `/metrics`

## CI/CD & Deployment

**Hosting:**
- Self-hosted - Single binary or Docker (`deploy/docker/Dockerfile` → `gcr.io/distroless/static-debian12:nonroot`)
  - Deployment: systemd (`deploy/paymux.service`), Caddy (`deploy/Caddyfile` with on-demand TLS ask), or nginx (`deploy/nginx/`)
  - Environment vars: `/etc/paymux/paymux.env` (or container env); master key file recommended

**CI Pipeline:**
- GitHub Actions - `.github/workflows/ci.yml` (checks, sharded race tests with Postgres, smoke, build, browser), `fuzz.yml`, `release.yml`, `npm-publish.yml`
  - Workflows: Bun 1.4.3 + Go from `go.mod`; gitleaks secrets scan; branch protection aggregator job `ci`
  - Secrets: Repo secrets for release signing / npm publish; test provider keys only via local `.env.test` overrides (not required for CI gate)

## Environment Configuration

**Development:**
- Required env vars: `PAYMUX_BASE_URL`, `PAYMUX_LISTEN`, `PAYMUX_MASTER_KEY` (or `_FILE`), typically `PAYMUX_ENV=development`, `PAYMUX_DATA_DIR`
- Secrets location: `.env` (gitignored when populated); never commit real keys; `.env.example` has placeholders only
- Mock/stub services: `connectors/simulator`; `PAYMUX_ALLOW_PRIVATE_WEBHOOKS=true` for local receivers; provider sandboxes via account flags

**Staging:**
- Same binary with separate `PAYMUX_DATA_DIR` / DB URL and provider sandbox credentials
- Use test-mode API keys and test webhook endpoints; keep master key distinct from production

**Production:**
- Secrets management: Host env file or secret manager injecting `PAYMUX_MASTER_KEY_FILE`, SMTP, OIDC, Litestream keys
- Failover/redundancy: Litestream restore for SQLite; PostgreSQL WAL/`pg_dump` for Postgres (see `docs/runbook.md`)
- Prefer `PAYMUX_CHECKOUT_URL` separate origin; HTTPS required except localhost

## Webhooks & Callbacks

**Incoming:**
- Payment providers - `POST /hooks/{provider_account_id}`
  - Verification: Per-connector `VerifyWebhook` (Stripe signature header, Razorpay/Cashfree/Whop/etc. secrets); then `ParseWebhook` → hub re-`FetchPayment` before state change
  - Events: Provider-specific sets published in `Info.WebhookEvents`; optional `ConfigureWebhook` from dashboard

- Customer return URLs - `/return/...` after provider checkout
  - Verification: Connector `HandleReturn` + authoritative `FetchPayment`

- MCP / OIDC / dashboard OAuth callbacks - Hub-hosted routes under dashboard and `/mcp` OAuth endpoints
  - Verification: PKCE, state, exact redirect URI, token binding

**Outgoing:**
- Application webhooks - Signed Standard Webhooks deliveries to merchant backends
  - Endpoint: Configured per app in dashboard (`Apps → Webhooks`); headers `webhook-id`, `webhook-timestamp`, `webhook-signature`
  - Retry logic: Default schedule immediate → 1m → 5m → 30m → 2h → 6h → 12h → 24h → 24h (`webhook_retry_schedule` setting); dashboard replay/redeliver
  - SSRF: Private/loopback blocked unless `PAYMUX_ALLOW_PRIVATE_WEBHOOKS=true`

- Operator notifications - Email / Telegram / Slack-compatible URL on payment/dispute/MCP events
  - Endpoint: SMTP server, Telegram Bot API, or `PAYMUX_OPS_WEBHOOK_URL`

---

*Integration audit: 2026-12-06*
*Update when adding/removing external services*
