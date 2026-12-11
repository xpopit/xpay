//! Database access for the xPay platform.
//!
//! Provides a pooled connection handle for SQLite (demo default) and
//! PostgreSQL (compatibility target), embedded sqlx migrations, and a small
//! set of runtime queries. **No sqlx compile-time query macros are used** —
//! everything here runs against a live pool so the workspace builds without a
//! database available at compile time.

use sqlx::postgres::{PgConnectOptions, PgPool, PgPoolOptions};
use sqlx::sqlite::{SqliteConnectOptions, SqlitePool, SqlitePoolOptions};
use sqlx::Row;
use std::path::Path;
use thiserror::Error;

use xpay_domain::{DomainError, OutboxEvent};

pub mod billing;
pub mod identity;
pub mod risk;
pub mod settlement;
pub mod tenancy;

pub use settlement::{ClaimedEvent, ALLOWED_ASSETS};

pub use billing::{
    current_period_ym, plan_def, valid_period_ym, InvoiceRow, PlanDef, DEFAULT_PLAN, PLANS,
};

pub use identity::{
    hash_password, hash_token, new_token, verify_password, ActivationResult, UserRow, WalletRow,
    MIN_PASSWORD_LEN, TOKEN_TTL_SECONDS,
};

pub use risk::{KycQueueRow, RiskEventRow};
pub use tenancy::{InviteRow, MembershipRow, TenantDomainRow, TenantRow};

/// Errors produced while connecting or querying.
#[derive(Debug, Error)]
pub enum DbError {
    #[error("database error: {0}")]
    Sqlx(#[from] sqlx::Error),

    #[error("unsupported database URL scheme: {0}")]
    UnsupportedScheme(String),

    #[error("invalid database URL: {0}")]
    InvalidUrl(String),

    #[error("failed to prepare sqlite storage path: {0}")]
    Storage(String),

    #[error("{0}")]
    Domain(#[from] DomainError),
}

/// Either engine behind the demo default (SQLite) or the compatibility
/// target (PostgreSQL).
#[derive(Debug, Clone)]
pub enum Database {
    Sqlite(SqlitePool),
    Postgres(PgPool),
}

const OUTBOX_SELECT: &str = "SELECT id, event_type, payload, created_at, published_at \
                             FROM outbox_events \
                             WHERE published_at IS NULL \
                             ORDER BY created_at, id";

/// Connect to the database described by `db_url` (see [`Database::connect`]).
pub async fn connect(db_url: &str) -> Result<Database, DbError> {
    Database::connect(db_url).await
}

impl Database {
    /// Connect to the database described by `db_url`.
    ///
    /// * `sqlite:…`  → pooled SQLite file (parent directory is created;
    ///   `create_if_missing` is always on, so `mode=rwc` in the default URL
    ///   is honoured even if the query string is ignored).
    /// * `postgres://…` / `postgresql://…` → pooled PostgreSQL.
    ///
    /// Unknown schemes fail fast instead of guessing.
    pub async fn connect(db_url: &str) -> Result<Database, DbError> {
        if db_url.starts_with("sqlite:") {
            let options = sqlite_options(db_url)?;
            let pool = SqlitePoolOptions::new()
                .max_connections(5)
                .connect_with(options)
                .await?;
            Ok(Database::Sqlite(pool))
        } else if db_url.starts_with("postgres://") || db_url.starts_with("postgresql://") {
            let options = db_url
                .parse::<PgConnectOptions>()
                .map_err(|err| DbError::InvalidUrl(err.to_string()))?;
            let pool = PgPoolOptions::new()
                .max_connections(5)
                .connect_with(options)
                .await?;
            Ok(Database::Postgres(pool))
        } else {
            let scheme = db_url.split(':').next().unwrap_or(db_url);
            Err(DbError::UnsupportedScheme(scheme.to_string()))
        }
    }

    /// Readiness probe: equivalent to `SELECT 1` against the configured URL.
    pub async fn ping(&self) -> Result<(), DbError> {
        // CAST(1 AS TEXT) is valid on both SQLite and PostgreSQL and avoids
        // engine-specific integer width decoding rules.
        match self {
            Database::Sqlite(pool) => {
                sqlx::query_scalar::<_, String>("SELECT CAST(1 AS TEXT)")
                    .fetch_one(pool)
                    .await?;
            }
            Database::Postgres(pool) => {
                sqlx::query_scalar::<_, String>("SELECT CAST(1 AS TEXT)")
                    .fetch_one(pool)
                    .await?;
            }
        }
        Ok(())
    }

    /// Apply embedded migrations (runs before the API or worker accept
    /// traffic). Re-running is idempotent: sqlx records applied versions in
    /// `_sqlx_migrations`.
    pub async fn run_migrations(&self) -> Result<(), DbError> {
        let migrator = sqlx::migrate!("../../migrations");
        match self {
            Database::Sqlite(pool) => {
                migrator
                    .run(pool)
                    .await
                    .map_err(|err| sqlx::Error::Migrate(Box::new(err)))?;
            }
            Database::Postgres(pool) => {
                migrator
                    .run(pool)
                    .await
                    .map_err(|err| sqlx::Error::Migrate(Box::new(err)))?;
            }
        }
        Ok(())
    }

    /// Poll unpublished outbox events (delivery-by-polling; no broker).
    pub async fn unpublished_outbox(&self, limit: i64) -> Result<Vec<OutboxEvent>, DbError> {
        // Parameter placeholders differ per engine (? vs $1), and row types
        // differ too, so each arm maps to the shared domain struct itself.
        match self {
            Database::Sqlite(pool) => {
                let rows = sqlx::query(&format!("{OUTBOX_SELECT} LIMIT ?"))
                    .bind(limit)
                    .fetch_all(pool)
                    .await?;
                Ok(rows
                    .iter()
                    .map(|row| OutboxEvent {
                        id: row.get("id"),
                        event_type: row.get("event_type"),
                        payload: row.get("payload"),
                        created_at: row.get("created_at"),
                        published_at: row.get("published_at"),
                    })
                    .collect())
            }
            Database::Postgres(pool) => {
                let rows = sqlx::query(&format!("{OUTBOX_SELECT} LIMIT $1"))
                    .bind(limit)
                    .fetch_all(pool)
                    .await?;
                Ok(rows
                    .iter()
                    .map(|row| OutboxEvent {
                        id: row.get("id"),
                        event_type: row.get("event_type"),
                        payload: row.get("payload"),
                        created_at: row.get("created_at"),
                        published_at: row.get("published_at"),
                    })
                    .collect())
            }
        }
    }

    /// Close the underlying pool (graceful shutdown / test teardown).
    pub async fn close(&self) {
        match self {
            Database::Sqlite(pool) => pool.close().await,
            Database::Postgres(pool) => pool.close().await,
        }
    }

    /// Low-level escape hatch to the SQLite pool, when this handle is SQLite.
    pub fn as_sqlite(&self) -> Option<&SqlitePool> {
        match self {
            Database::Sqlite(pool) => Some(pool),
            Database::Postgres(_) => None,
        }
    }

    /// Low-level escape hatch to the PostgreSQL pool, when this handle is
    /// PostgreSQL.
    pub fn as_postgres(&self) -> Option<&PgPool> {
        match self {
            Database::Postgres(pool) => Some(pool),
            Database::Sqlite(_) => None,
        }
    }
}

/// Parse a `sqlite:` URL manually so relative paths like
/// `sqlite://data/xpay.db?mode=rwc` keep working regardless of `url` crate
/// host/path splitting.
fn sqlite_options(db_url: &str) -> Result<SqliteConnectOptions, DbError> {
    let rest = db_url
        .strip_prefix("sqlite:")
        .ok_or_else(|| DbError::InvalidUrl(db_url.to_string()))?;
    let rest = rest.strip_prefix("//").unwrap_or(rest);
    let path = rest.split('?').next().unwrap_or(rest);

    let mut options = SqliteConnectOptions::new().create_if_missing(true);

    if path.is_empty() || path == ":memory:" {
        options = options.in_memory(true);
        return Ok(options);
    }

    let file = Path::new(path);
    if let Some(parent) = file.parent() {
        if !parent.as_os_str().is_empty() {
            std::fs::create_dir_all(parent)
                .map_err(|err| DbError::Storage(format!("{}: {err}", parent.display())))?;
        }
    }
    Ok(options.filename(file))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_sqlite_url(dir: &Path) -> String {
        format!("sqlite://{}/xpay.db?mode=rwc", dir.display())
    }

    #[tokio::test]
    async fn sqlite_migration_on_tempfile_creates_tables_and_is_idempotent() {
        let dir = tempfile::tempdir().expect("tempdir");
        let url = temp_sqlite_url(dir.path());

        let db = Database::connect(&url).await.expect("connect sqlite");
        db.run_migrations().await.expect("first migration run");
        // Re-running migrations must be a no-op, not an error.
        db.run_migrations().await.expect("second migration run");

        let pool = db.as_sqlite().expect("sqlite handle");
        let rows = sqlx::query("SELECT name FROM sqlite_master WHERE type = 'table' ORDER BY name")
            .fetch_all(pool)
            .await
            .expect("list tables");
        let names: Vec<String> = rows.iter().map(|row| row.get("name")).collect();

        assert!(names.iter().any(|n| n == "outbox_events"), "{names:?}");
        assert!(names.iter().any(|n| n == "idempotency_keys"), "{names:?}");
        assert!(names.iter().any(|n| n == "_sqlx_migrations"), "{names:?}");

        // The worker's poll query must succeed against the migrated schema.
        let batch = db.unpublished_outbox(10).await.expect("poll outbox");
        assert!(batch.is_empty());

        db.close().await;
    }

    #[tokio::test]
    async fn ping_succeeds_on_fresh_sqlite_database() {
        let dir = tempfile::tempdir().expect("tempdir");
        let db = Database::connect(&temp_sqlite_url(dir.path()))
            .await
            .expect("connect sqlite");
        db.ping().await.expect("ping");
        db.close().await;
    }

    #[tokio::test]
    async fn unsupported_scheme_is_rejected() {
        let err = Database::connect("redis://localhost:6379")
            .await
            .expect_err("must reject unknown scheme");
        assert!(matches!(err, DbError::UnsupportedScheme(s) if s == "redis"));
    }
}
