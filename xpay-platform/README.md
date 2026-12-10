# xPay platform — Phase 02 infrastructure

Rust workspace for the xPay payment platform: an Axum API and a Tokio
outbox-worker as separate processes, sharing a domain crate and a sqlx
database crate. SQLite is the demo default; PostgreSQL is the compatibility
target. Real money is **OFF** by default — demo runs use test data only.

Owner decisions (2026-12-06): **no SurrealDB, no Redis, no NATS/JetStream,
no Kubernetes.** There is no broker — the worker delivers committed events by
polling the `outbox_events` table.

## Layout

```
xpay-platform/
├── Cargo.toml               # workspace (edition 2021)
├── migrations/0001_init.sql # outbox_events + idempotency_keys
├── crates/
│   ├── xpay-domain/         # pure types, errors, outbox structs, config
│   ├── xpay-db/             # sqlx pool + embedded migrations (runtime queries only)
│   ├── xpay-api/            # axum binary: GET /health, GET /ready
│   └── xpay-worker/         # tokio binary: polls outbox every 2s
├── Dockerfile               # multi-stage, bookworm-slim, non-root, curl
├── docker-compose.yml       # exactly three services: db, api, worker
├── .env.example
├── Makefile
└── README.md
```

## Quickstart — local demo with SQLite

Requires Rust via rustup (edition 2021). The workspace pins `1.100.1` with
the `rustfmt` and `clippy` components in [`rust-toolchain.toml`](rust-toolchain.toml),
so rustup installs anything missing automatically before the gates run.
No services to install: the SQLite file `data/xpay.db` is created on demand.

```sh
cd xpay-platform
cargo run -p xpay-api      # listens on 0.0.0.0:8080
cargo run -p xpay-worker   # separate terminal; polls outbox every 2s
```

Check it:

```sh
curl -s localhost:8080/health   # {"status":"ok"}
curl -s localhost:8080/ready    # {"status":"ready"} (503 if the DB is down)
```

Migrations run at startup, before either process accepts traffic.

## Quickstart — Docker Compose with PostgreSQL

```sh
cd xpay-platform
docker compose up --build
```

* `db` — `postgres:17-alpine`, named volume `pgdata`, `pg_isready` healthcheck
* `api` — published at **http://localhost:18080** (container port 8080),
  healthchecked with `curl -f http://localhost:8080/health`
* `worker` — same `DB_URL`, starts only after `db` is healthy

`docker compose down` stops everything (`docker compose down -v` also drops
the volume).

## Configuration (environment, with defaults)

| Variable    | Default                            | Notes                              |
| ----------- | ---------------------------------- | ---------------------------------- |
| `DB_URL`    | `sqlite://data/xpay.db?mode=rwc`   | SQLite demo default; compose sets a `postgres://…` URL |
| `API_PORT`  | `8080`                             | API bind port (`0.0.0.0:${API_PORT}`) |
| `RUST_LOG`  | `info`                             | tracing filter                     |
| `LOG_FORMAT`| `pretty`                           | `pretty` \| `json`                 |
| `REAL_MONEY`| `false`                            | live money OFF; test data only     |

Invalid values fail startup (fail fast). See `.env.example` (no secrets).

## Gates

Run from this directory, in order — all must pass:

```sh
cargo fmt --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
docker compose config
```

Then a real stack run: `docker compose up --build -d`, wait for the `api`
healthcheck to turn healthy, and verify

```sh
curl -fsS localhost:18080/health   # from the host → {"status":"ok"}
docker compose exec api curl -fsS localhost:8080/ready
```

Makefile shortcuts: `make fmt`, `make clippy`, `make test`, `make up`,
`make down`.

## Notes

* `xpay-db` uses **runtime sqlx queries only** — no `query!`/`query_as!`
  macros, so the workspace compiles without a database at build time;
  migrations are embedded via `sqlx::migrate!` and applied before serving.
* The worker logs each polled batch structurally (`batch_size`, `event_ids`,
  `event_types`) and shuts down gracefully on Ctrl-C (and SIGTERM).
* Phase 02 ships the infrastructure skeleton only: AutoPeer payment
  operations (D01), referral/commission operations (D04) and game provider
  adapters (D05) are blocked on owner decisions and are not built here.
