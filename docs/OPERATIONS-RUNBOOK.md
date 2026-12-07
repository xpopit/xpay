# xPay operations runbook — staging

Operational procedures for a **staging** deployment: isolation from dev, TLS,
secrets, monitoring and alerting, backup/restore, and rollback. Every command
in this file was executed on 2026-12-08 on a local machine (macOS, Docker
29.4.0, Docker Compose v5.1.2, PostgreSQL 17.12, Go 1.27.4); the evidence for
each section is under `.re/round2/logs/` and `.re/round2/evidence/`.

Scope: **local/staging only**. Nothing here touches a production payment
system, and no production credentials belong in any file it names.

Related documents: [runbook.md](runbook.md) (product runbook: install,
upgrades, backups, monitoring), [QA-PLAN.md](QA-PLAN.md) (gates),
[PAYMENT-INVARIANTS.md](PAYMENT-INVARIANTS.md).

---

## 1. Staging isolation (env, data, ports)

Staging is separated from dev by three independent things, so a mistake in one
does not leak into the other:

| | dev (default) | staging (this runbook) |
|---|---|---|
| Environment file | `.env` (gitignored) | `deploy/staging.env` (gitignored) |
| Data | `./data/`, volume `pgdata` | volume `paymux-staging-data`, volume `paymux-staging-pgdata` |
| Public port | `:8080` | `127.0.0.1:18081` |
| Internal port (metrics, pprof, TLS-ask) | `127.0.0.1:9100` | `127.0.0.1:19100` |
| Postgres port | (dev compose: host `18080` for the API) | `127.0.0.1:15432` (hub stack), `127.0.0.1:15433` (platform stack) |
| Compose project | `xpay-platform` (dev) | `paymux-staging` / `xpay-staging` |

`PAYMUX_ENV` accepts only `production` or `development`
(`internal/config/config.go:118-122`), so there is no third "staging" flag.
Staging deliberately runs `PAYMUX_ENV=production`: it must behave like
production (master key required, 2FA enforced, `PAYMUX_DEV_SKIP_2FA` refused —
`internal/config/config.go:187-193`). Isolation comes from the file, volumes
and ports above, not from a weaker flag.

### Hub stack (Paymux)

```sh
cp deploy/staging.env.example deploy/staging.env
$EDITOR deploy/staging.env          # master key + staging DB password + alert sink
docker compose --env-file deploy/staging.env \
  -f deploy/docker-compose.staging.yml up -d --build
curl -fsS http://127.0.0.1:18081/healthz          # liveness
curl -fsS http://127.0.0.1:18081/readyz           # db, migrations, jobs, scheduler
```

With PostgreSQL instead of the default SQLite in the volume:

```sh
docker compose --env-file deploy/staging.env \
  -f docker-compose.staging.yml --profile pg up -d
# then set PAYMUX_STAGING_DATABASE_URL in deploy/staging.env and restart `hub`
```

`deploy/staging.env` holds the master key, the staging Postgres password and
the alert sink. It is listed in `.gitignore` (as are `xpay-platform/.env.staging`
and `.env.staging`), and `git check-ignore` confirms all three are ignored.

### Platform stack (xpay-platform)

The checked-in `xpay-platform/docker-compose.yml` is the **dev** stack: it
publishes host port `18080` with the hardcoded `xpay`/`xpay` password
(`xpay-platform/docker-compose.yml:9-11,24`). The staging overlay replaces the
ports, credentials and volume (`!override`, so the dev ports are not also
published) and renames the project to `xpay-staging`:

```sh
cd xpay-platform
cp .env.staging.example .env.staging && $EDITOR .env.staging
docker compose --env-file .env.staging \
  -f docker-compose.yml -f docker-compose.staging.yml config   # must exit 0
docker compose --env-file .env.staging \
  -f docker-compose.yml -f docker-compose.staging.yml up -d --build
curl -fsS http://127.0.0.1:18082/health
```

Rendered and checked on 2026-12-08 (`.re/round2/logs/staging-hub-config.txt`,
`staging-platform-config.txt`):

```
$ docker compose --env-file deploy/staging.env -f deploy/docker-compose.staging.yml config
exit=0            # name: paymux-staging, published "18081"/"19100", volume paymux-staging-data
$ docker compose --env-file xpay-platform/.env.staging \
    -f xpay-platform/docker-compose.yml -f xpay-platform/docker-compose.staging.yml config
exit=0            # name: xpay-staging, published "18082"/"15433", volume staging-pgdata
$ docker compose -f xpay-platform/docker-compose.yml config     # dev stack untouched
exit=0
```

---

## 2. TLS

### What the repo ships

* [`deploy/Caddyfile`](../deploy/Caddyfile) — Caddy in front of the hub.
  `on_demand_tls` asks the hub's internal listener
  `http://127.0.0.1:9100/internal/tls-allow` before issuing a certificate for
  an app custom domain (`deploy/Caddyfile:14-23`), so strangers cannot make the
  hub spend the CA's issuance budget. The hub's own host gets a normal
  certificate (`deploy/Caddyfile:26-46`); everything else is an `https://`
  catch-all with `tls { on_demand }` (`deploy/Caddyfile:53-61`).
* [`deploy/nginx/paymux.example.com.conf`](../deploy/nginx/paymux.example.com.conf)
  — nginx on a second device, certificates under `/etc/ssl/...`
  (`deploy/nginx/paymux.example.com.conf:42-45`), TLS 1.2/1.3
  (`:44`), HSTS (`:47`). It has **no** on-demand TLS: one server block and one
  certificate per app domain (documented at `:17-20`). It must never proxy the
  internal listener (`:15-16`).

Neither file is staging-specific: both assume a real host name and a real
certificate.

### Staging, no public DNS (what this runbook uses)

Two options, both verified locally:

**Caddy with its internal CA** — [`deploy/staging/Caddyfile`](../deploy/staging/Caddyfile):

```sh
caddy validate --config deploy/staging/Caddyfile     # or: docker run --rm -v $PWD/deploy/staging/Caddyfile:/etc/caddy/Caddyfile:ro caddy:2.10.2 caddy validate --config /etc/caddy/Caddyfile
caddy run --config deploy/staging/Caddyfile
caddy trust --config deploy/staging/Caddyfile        # puts the CA in this machine's trust store
```

Executed on 2026-12-08:

```
$ docker run --rm -v .../deploy/staging/Caddyfile:/etc/caddy/Caddyfile:ro caddy:2.10.2 caddy validate --config /etc/caddy/Caddyfile
Valid configuration
exit=0
```

**Self-signed certificate for the nginx path** —
[`deploy/staging/gen-self-signed.sh`](../deploy/staging/gen-self-signed.sh):

```sh
deploy/staging/gen-self-signed.sh pay.staging.example.test /etc/ssl/staging
# writes fullchain.pem, privkey.pem (0600), staging-ca.pem — paths match deploy/nginx/paymux.example.com.conf
```

Executed:

```
$ deploy/staging/gen-self-signed.sh pay.staging.example.test /tmp/xpay-staging-tls
subject=CN = pay.staging.example.test
notAfter=Mar 11 19:03:38 2029 GMT
X509v3 Subject Alternative Name:
    DNS:pay.staging.example.test, DNS:localhost, IP Address:127.0.0.1
exit=0
# modulus of the certificate == modulus of the private key (sha256 of both: 995e50a1…)
# privkey mode: 600
```

Import `staging-ca.pem` into the test devices' trust stores (or use
`--insecure`); it is not a publicly trusted CA.

### Staging **with** DNS

Copy `deploy/Caddyfile`, replace `pay.example.com` and the e-mail address, and
temporarily point the ACME directory at Let's Encrypt's **staging** endpoint
(`https://acme-staging-v02.api.letsencrypt.org/directory`) so a broken config
does not burn production rate limits. Remove it before the real certificate.
`PAYMUX_BASE_URL` must then be the `https://` origin
(`internal/config/config.go:418-426`: `http://` is accepted only for
localhost/`*.test` names).

---

## 3. Secrets

### Rules

* Real values live only in gitignored files: `.env`, `.env.test`,
  `.env.staging`, `deploy/staging.env`, `xpay-platform/.env.staging`
  (`.gitignore:4-8`). Tracked templates are `.env.example`,
  `.env.test.example`, `deploy/staging.env.example`,
  `xpay-platform/.env.staging.example` — placeholders only.
* Never put a production master key, provider credential or database password
  in a staging file; staging gets its own key
  (`head -c32 /dev/urandom | base64`).
* The hub masks what it logs: the database URL is logged with the password
  redacted (observed in `.re/round2/logs/hub-seed.log`:
  `"url":"postgres://[redacted]@127.0.0.1:15432/xpay_staging?sslmode=disable"`)
  and the alert body redacts the provider key it quotes
  (`sk_test_**********************mnop`, see §4).
* Log redaction is covered by `internal/redact` (plus the audit-logging and
  file-mode secret tests).

### Checks executed on 2026-12-08

```
$ git ls-files | grep -iE '(^|/)\.env($|\.)|secret|credential|\.pem$|\.key$|\.p12$'
.env.example  .env.test.example  xpay-platform/.env.example  (+ source/test files)
exit=0        # no .env, .key, .pem or credential file is tracked

$ git log --all --diff-filter=A --name-only --sort= -u | grep -iE '\.env|secret|\.pem|\.key$'
# only the .example templates and *_test.go / internal/{secrets,redact} sources —
# no environment file was ever added to history
exit=0

$ gitleaks git --redact --report-path .re/round2/logs/gitleaks-git.json .
1576 commits scanned, ~12.88 MB in 1.86s
leaks found: 9
exit=1
```

All nine findings were opened at their commit and read
(`.re/round2/logs/gitleaks-finding-values.txt`). Every one is a synthetic test
fixture, not a credential:

| file:line | value found |
|---|---|
| `internal/testenv/testenv.go:93` | default for a test env var, `abcdEFGH1234ijklMNOP5678` |
| `connectors/paddle/sdk_test.go:15` | `test_7d279f61a3499fed520f7cd8c08` |
| `connectors/paddle/paddle_test.go:25` | `pdl_sdbx_apikey_…` (sandbox-shaped) |
| `internal/connectors/audit_pay_mode_test.go:25` | `sk_test_0123456789` fixture |
| `internal/httpapi/rejected_internal_test.go:34` | `key_secret_9f8e7d6c5b4a` |
| `internal/connectors/knownsecrets_test.go:23` | `second_key_456` |
| `paymux_logscan_test.go:35` | doc-example JWT |
| `internal/redact/redact_test.go:140` | doc-example JWT |
| `connectors/stripe/testdata/event_invoice_paid_api2026.json:166` | UUID idempotency key |

Their fingerprints are **not** in `.gitleaksignore`, which is why the local
full-history scan exits 1. CI runs gitleaks over the whole history as well
(`.github/workflows/ci.yml:289-302`); CI's own verdict was **not run** here
(no `gh` CLI on this machine). Adding these nine fingerprints to
`.gitleaksignore` is a one-line-each change the owner should make deliberately
— they were not added in this round.

Redaction tests:

```
$ go test ./internal/redact/... -count=1
ok  github.com/velixio/paymux/internal/redact  4.805s        exit=0
$ go test ./internal/logging/... ./internal/store/... -run 'Secret|Filemode|Audit' -count=1
ok  github.com/velixio/paymux/internal/logging  0.535s       exit=0
ok  github.com/velixio/paymux/internal/store    0.460s       exit=0
```

---

## 4. Monitoring and alerting

### Endpoints

| URL | What | Bound to |
|---|---|---|
| `GET /healthz` | liveness | public listener |
| `GET /readyz` | database, pending migrations, job queue, scheduler | public listener |
| `GET /metrics` | Prometheus | **internal listener only** (`internal/server/server.go:73-76`) |
| `GET /debug/pprof/` | pprof | internal listener only |

Staging publishes the internal listener on the host loopback
(`127.0.0.1:19100`) so a scrape works from this machine and nothing else can
reach it. Verified:

```
$ curl -fsS http://127.0.0.1:19105/metrics          # internal listener
paymux_build_info{version="dev",db="postgres"} 1
paymux_jobs_depth{state="dead"} 0
paymux_jobs_depth{state="done"} 0
paymux_jobs_depth{state="pending"} 0
paymux_jobs_depth{state="running"} 0
paymux_jobs_oldest_pending_seconds 0
paymux_logs_queue_depth 0
paymux_webhook_deliveries_failed_total 0
paymux_heartbeat_last_run_timestamp_seconds 1.79667148e+09
exit=0
$ curl -o /dev/null -w '%{http_code}' http://127.0.0.1:18085/metrics
404                                     # the public listener does not serve it
```

The **stuck/pending item** signals are `paymux_jobs_depth{state="pending"}`,
`paymux_jobs_oldest_pending_seconds`, `paymux_logs_queue_depth`
(`pkg/hub/paymux.go:681-693`, `internal/dblog/metrics.go:12`) and
`paymux_payments_total{status="pending"}` (`pkg/hub/metrics.go:21`).

Alerts are delivered by `internal/notify` from `PAYMUX_OPS_WEBHOOK_URL`
(Slack-compatible JSON) and/or `PAYMUX_OPS_EMAILS` (`internal/notify/alerts.go:49-58`).
Identical alerts are rate-limited to one per 10 minutes
(`internal/notify/alerts.go:30`); every raise is also stored for the
dashboard's alerts page (`:40-45`).

### Imbalance and pending-item alerts (where they come from)

| Alert | Severity | Raised by | Trigger |
|---|---|---|---|
| `recon.failed` | critical | `internal/reconcile/reconcile.go:265-267` | Reconciliation run fails — provider unreachable, credentials wrong, listing error. This is the "books do not balance" alert. |
| `refund.exceeds_balance` | critical | `internal/core/refund_result.go:159` | A refund would take the balance below zero. |
| `payout.snapshot_mismatch` | critical | `internal/payouts/payouts.go:740,864` | Payout balance snapshot disagrees with the ledger. |
| `payment.needs_review` | warning | `internal/core/hold.go:109,185`, `attempts.go:560` | Payment held for review (duplicate, risk, review reason). |
| `provider.silent` | warning | `internal/housekeeping/housekeeping.go:423` | Provider shows payments but no verified webhook arrived in the window. |
| `provider.sandbox_on_live` | critical | `internal/connectors/connectors.go:747` | A live account holds sandbox credentials; it is disabled at startup (`:753-797`). |
| `hook.failed` | warning | `pkg/hub/hooks.go:483-491` | An outbound app webhook exhausted its retries. |

Operator path for the reconciliation alert: **Dashboard → Reconciliation →
Run now** for the account (POST `/dashboard/reconciliation/run`,
`internal/dashboard/recon.go:43`, which enqueues `recon.account`,
`internal/reconcile/reconcile.go:227-237`).

### Local alert stub and a real trigger

```sh
# 1. stub: logs every POST to .re/round2/logs/alert-stub.txt
python3 -u .re/round2/data/alert_stub.py .re/round2/logs/alert-stub.txt &

# 2. hub with PAYMUX_OPS_WEBHOOK_URL=http://127.0.0.1:19099/alerts
#    (see .re/round2/alert-drill.sh for the full environment)

# 3. create a provider account whose reconciliation must fail, then run it:
paymux provider add --connector stripe --name ReconProbe --mode test --config-file stripe-test.json
curl -b cookies -X POST http://127.0.0.1:18085/dashboard/reconciliation/run \
  --data-urlencode "csrf=$CSRF" --data-urlencode "account_id=$PA_ID"
```

Executed end to end (`.re/round2/logs/alert-drill-run2.txt`, `DRILL_EXIT=0`):

```
$ bash .re/round2/alert-drill.sh
...
POST /setup=200                      exit=0
created stripe provider account "ReconProbe" (pa_01m98zfj5nes7vsp61par0he53, test)   exit=0
POST /dashboard/reconciliation/run=303          exit=0
--- stub log ---
2026-12-08T02:25:23 path=/alerts content-type=application/json
body={"text":"[CRITICAL] recon.failed: Reconciliation of stripe account ReconProbe failed:
 listing payments: connector: invalid credentials: stripe: HTTP 401 invalid_request_error :
 Invalid API Key provided: sk_test_**********************mnop
 (provider_account=pa_01m98zfj5nes7vsp61par0he53 run=rcr_01m98zfjdsfxnvfxvza06n3mrc)"}
--- metrics after ---
paymux_jobs_depth{state="done"} 1
paymux_provider_requests_total{connector="stripe",outcome="client_error"} 1
DRILL_EXIT=0
```

Note the redaction in the alert body: the provider key is masked before it
leaves the process.

Email alerts need `PAYMUX_SMTP_HOST`/`_PORT`/`_USERNAME`/`_PASSWORD`/`_FROM`
plus `PAYMUX_OPS_EMAILS`; leave `PAYMUX_SMTP_HOST` unset to disable mail
(`docs/runbook.md`, configuration reference). The webhook channel needs no
SMTP and is what the stub above exercises.

---

## 5. Backup and restore

Back up **three** things: the database, the master key, and the environment
file. Procedures for production (Litestream to S3, `pg_dump` + WAL archiving)
are in [runbook.md § Backups and restore](runbook.md#backups-and-restore);
this section is the staging drill that proves them.

### Drill results (executed 2026-12-08, `.re/round2/logs/backup-drill-v2.txt`, exit 0)

**PostgreSQL 17.12** (container `paymux-staging-db-1`, 194 rows across 72 tables):

| Step | Command | Result |
|---|---|---|
| counts + per-table md5 **before** | `psql -c "…count(*) … md5(string_agg(row_to_json(t)::text, chr(10) ORDER BY …))…"` | `.re/round2/logs/pg2-counts-before.txt`, `pg2-checksums-before.txt` |
| backup | `docker exec … pg_dump -U xpay_staging -d xpay_staging -Fc -f /tmp/xpay-staging-v2.dump` | `exit=0`, sha256 recorded |
| loss | `DROP SCHEMA public CASCADE; CREATE SCHEMA public;` | `SELECT count(*) FROM orgs` → `exit=1` (relation does not exist) |
| restore | `docker exec … pg_restore -U xpay_staging -d xpay_staging --no-owner --exit-on-error /tmp/xpay-staging-v2.dump` | `exit=0` |
| counts **after** | same query | `diff` → **identical, exit=0** |
| checksums **after** | same query | `diff` → **identical, exit=0** |

**SQLite** (fresh hub, first-run setup, one pending payment, 7 audit rows):

| Step | Command | Result |
|---|---|---|
| counts + `.dump` sha256 before | `sqlite3 paymux.db "SELECT … count(*) …"` / `sqlite3 paymux.db .dump \| shasum -a 256` | `sqlite2-counts-before.txt`, `sqlite2-dumpsha-before.txt` |
| backup (app) | `paymux backup --to paymux.backup.db` (VACUUM INTO, `internal/cli/backup.go:28-30`) | `exit=0` |
| backup (runbook's second path) | `sqlite3 paymux.db ".backup '…'"` | `exit=0` |
| loss | `rm -f paymux.db paymux.db-wal paymux.db-shm` | open → `exit=1` |
| restore | `cp paymux.backup.db paymux.db` | counts `diff` **exit=0**, `.dump` sha `diff` **exit=0** |
| cross-check | restore from the `sqlite3 .backup` file | `.dump` sha `diff` **exit=0** |

**Litestream** (v0.5.19, local `file` replica — the S3 replica in
`deploy/litestream.yml` needs object-storage credentials, so it was not used):

```
$ litestream replicate -config …/litestream.v2.yml &
$ litestream status -config …/litestream.v2.yml
/Volumes/.../paymux.db  ok  0000000000000001  33 kB     exit=0
$ rm -f paymux.db paymux.db-wal paymux.db-shm
$ litestream restore -config …/litestream.v2.yml -o …/paymux.db …/paymux.db   exit=0
counts diff vs before                      exit=0   (orgs 1, users 1, apps 2, payments 1, provider_accounts 1, audit_log 7)
raw .dump sha diff                         exit=1   ← only litestream's own tables
.dump filtered of _litestream | diff       exit=0   ← identical, sha 30855a1e… on both sides
```

The raw dump differs only because litestream creates `_litestream_seq` and
`_litestream_lock`; with those two lines removed the dumps are byte-identical.

### Caveats found during the drill (do not trip over these)

1. **`paymux db copy` does not order tables by foreign keys.**
   `copyOrder` puts `orgs` first and sorts the rest alphabetically
   (`internal/store/copy.go:170-182`), so a copy fails as soon as a table whose
   name sorts before its parent has rows:
   `copying user_enrolment_tokens: ERROR: … violates foreign key constraint
   "user_enrolment_tokens_user_id_fkey" (SQLSTATE 23503)` (exit=1, both
   directions). The drill therefore uses `pg_dump`/`pg_restore` for PostgreSQL
   and `paymux backup` / `sqlite3 .backup` / litestream for SQLite, and computes
   checksums with `md5(string_agg(row_to_json(...)))` instead.
2. **Two SQLite databases in one directory cannot be opened by the same
   process**: `store.Open` takes a per-data-directory `paymux.lock`
   (`…/sqlite/paymux.lock`), so
   `paymux db copy --from sqlite://dir/a.db --to sqlite://dir/b.db` fails with
   `database is locked by another paymux process`. Put each database in its own
   directory (or use PostgreSQL).
3. **The CLI needs the data-dir lock on SQLite**: stop `paymux serve` first, or
   use PostgreSQL (stated in `internal/cli/provider.go:36-38`). On PostgreSQL the
   CLI runs beside the hub — that is how the drill created the provider account
   while the hub was up.
4. `litestream list` takes no `-config` flag (it talks to a running daemon);
   `litestream status -config …` and `litestream restore -config …` do.

### After any restore

1. Start the hub, check `/readyz`.
2. **Reconciliation → Run now** for every provider account (the restore point
   is behind real life).
3. Check *Disputes* for deadlines that passed; re-enable provider webhooks that
   were switched off.
4. Replay failed outbound webhooks per app (*App → Webhooks → Deliveries*).
5. Confirm the metrics in §4 come back (`paymux_jobs_depth`,
   `paymux_payments_total`).

---

## 6. Rollback

Migrations only move forward; a binary rollback **requires** the backup taken
before the upgrade (`docs/installation.md`, `docs/runbook.md § Upgrades`).

1. **Before every change** (upgrade, migration, config change):
   ```sh
   paymux backup --to /backups/pre-change-$(date +%Y%m%dT%H%M%S).db   # SQLite
   pg_dump -Fc -d paymux -f /backups/pre-change-$(date +%Y%m%dT%H%M%S).dump
   # keep a copy of paymux.env / deploy/staging.env and of the master key
   ```
2. **Detect**: `/readyz` not ready, `journalctl -u paymux -n 100` (or
   `docker logs`), a failing check in §4, or a bad payment outcome.
3. **Decide**:
   * *Bad binary, migrations not applied* → replace the binary/image with the
     previous one and restart.
   * *Bad binary, migrations applied* → restore the backup from step 1 **and**
     the previous binary, then start.
   * *Bad data, no code change* → restore the backup (§5) and start.
4. **Roll back** (staging compose example):
   ```sh
   git checkout <last-good-sha> -- deploy/ docs/          # or rebuild the previous tag
   docker compose --env-file deploy/staging.env \
     -f deploy/docker-compose.staging.yml up -d --build
   curl -fsS http://127.0.0.1:18081/readyz
   ```
   systemd/Bare-metal: install the previous `paymux` binary and
   `systemctl restart paymux`; with Litestream, restore first (runbook §
   Backups and restore).
5. **Verify**: `/readyz` 200, metrics in §4, a test-mode payment end to end,
   then the catch-up list in §5 ("After any restore").
6. **Never** roll back by editing ledger, payment or refund rows by hand —
   restore instead (`PAYMENT-INVARIANTS.md`).

---

## 7. Checklist

- [ ] `deploy/staging.env` exists, is gitignored, holds a staging-only master
      key and a staging-only database password.
- [ ] `docker compose … config` exits 0 for both stacks; staging ports
      (18081/19100/15432, 18082/15433) do not collide with dev (8080/9100/18080).
- [ ] TLS: `caddy validate` exits 0 (or the self-signed script produced a
      matching key pair); `PAYMUX_BASE_URL` is `https://` once DNS exists.
- [ ] `gitleaks git` findings reviewed; no tracked `.env`; redaction tests pass.
- [ ] `/metrics` answers on the internal listener only; the alert stub receives
      a real `recon.failed`.
- [ ] Backup restore drill: counts **and** checksums identical before/after for
      both PostgreSQL and SQLite.
- [ ] Rollback: last pre-change backup and the previous binary are on hand
      before anything is changed.
