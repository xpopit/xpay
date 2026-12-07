//! xPay outbox worker (Phase 02 infrastructure skeleton).
//!
//! Polls the `outbox_events` table every 2 seconds and writes a structured
//! log line per batch. Delivery semantics (marking events published) and real
//! business logic arrive in later phases; there is no broker — polling the
//! database is the delivery mechanism (ADR 0001/0002).

use std::time::Duration;

use anyhow::Context;
use xpay_domain::{Config, LogFormat};

/// How often the outbox is polled.
const OUTBOX_POLL_INTERVAL: Duration = Duration::from_secs(2);
/// Maximum events read per poll.
const OUTBOX_BATCH_LIMIT: i64 = 100;

/// Initialise tracing from `LOG_FORMAT` + `RUST_LOG` (defaults: pretty, info).
fn init_tracing(config: &Config) {
    let filter = tracing_subscriber::EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new(&config.rust_log));
    match config.log_format {
        LogFormat::Pretty => tracing_subscriber::fmt().with_env_filter(filter).init(),
        LogFormat::Json => tracing_subscriber::fmt()
            .json()
            .with_env_filter(filter)
            .init(),
    }
}

/// Resolve on Ctrl-C (and SIGTERM under Unix, so `docker compose stop` is
/// graceful too).
async fn shutdown_signal() {
    let ctrl_c = async {
        tokio::signal::ctrl_c()
            .await
            .expect("failed to install Ctrl-C handler");
    };

    #[cfg(unix)]
    let terminate = async {
        tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
            .expect("failed to install SIGTERM handler")
            .recv()
            .await;
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => {},
        _ = terminate => {},
    }
    tracing::info!("shutdown signal received");
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let config = Config::from_env().context("invalid configuration")?;
    init_tracing(&config);

    tracing::info!(
        log_format = config.log_format.as_str(),
        real_money = config.real_money,
        poll_interval_secs = OUTBOX_POLL_INTERVAL.as_secs(),
        "starting xpay-worker"
    );
    if config.real_money {
        tracing::warn!("REAL_MONEY=true: live-money mode requested; Phase 02 runs test data only");
    } else {
        tracing::info!("real money disabled (demo/test data only)");
    }

    // Fail fast when the configured engine is unusable, then apply migrations
    // before polling (same sequence as the API).
    let db = xpay_db::connect(&config.db_url)
        .await
        .context("failed to connect to database")?;
    db.run_migrations()
        .await
        .context("failed to run migrations")?;
    tracing::info!("migrations applied; polling outbox");

    let mut ticker = tokio::time::interval(OUTBOX_POLL_INTERVAL);
    ticker.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);

    let shutdown = shutdown_signal();
    tokio::pin!(shutdown);

    loop {
        tokio::select! {
            _ = ticker.tick() => {
                match db.unpublished_outbox(OUTBOX_BATCH_LIMIT).await {
                    Ok(batch) => {
                        let event_ids: Vec<&str> =
                            batch.iter().map(|event| event.id.as_str()).collect();
                        let event_types: Vec<&str> =
                            batch.iter().map(|event| event.event_type.as_str()).collect();
                        tracing::info!(
                            batch_size = batch.len(),
                            event_ids = ?event_ids,
                            event_types = ?event_types,
                            "outbox batch polled"
                        );
                    }
                    Err(err) => {
                        tracing::error!(error = %err, "outbox poll failed");
                    }
                }
            }
            _ = &mut shutdown => {
                tracing::info!("stopping outbox polling");
                break;
            }
        }
    }

    db.close().await;
    tracing::info!("xpay-worker shut down cleanly");
    Ok(())
}
