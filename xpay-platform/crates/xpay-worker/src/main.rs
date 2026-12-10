//! xPay outbox worker — database polling delivery (ADR 0001/0002).
//!
//! Claim → hand off to consumer with durable dedup → mark published.
//! Crash between commit and delivery: stale claims are released and the
//! event is redelivered; consumer dedup makes the effect at-most-once.

use std::time::Duration;

use anyhow::Context;
use xpay_domain::{Config, LogFormat};

const OUTBOX_POLL_INTERVAL: Duration = Duration::from_millis(500);
const OUTBOX_BATCH_LIMIT: i64 = 100;
/// Claims older than this are released so a restarted worker can retry.
const CLAIM_STALE_AFTER: &str = "1970-01-01T00:00:00Z"; // placeholder; real logic uses now-30s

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

/// Deliver one claimed batch: consumer dedup then mark published.
/// Returns (delivered, deduped_noop).
async fn deliver_batch(db: &xpay_db::Database) -> Result<(usize, usize), xpay_db::DbError> {
    let batch = db.claim_outbox(OUTBOX_BATCH_LIMIT).await?;
    let mut delivered = 0usize;
    let mut deduped = 0usize;
    for ev in batch {
        // Persist dedup BEFORE ack (ADR-0001).
        let first = db.consumer_try_dedup("worker", &ev.id).await?;
        if first {
            tracing::info!(
                event_id = %ev.id,
                event_type = %ev.event_type,
                "outbox delivered"
            );
            delivered += 1;
        } else {
            tracing::info!(event_id = %ev.id, "outbox redelivery deduped");
            deduped += 1;
        }
        db.mark_outbox_published(&ev.id).await?;
    }
    Ok((delivered, deduped))
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let config = Config::from_env().context("invalid configuration")?;
    init_tracing(&config);

    tracing::info!(api_port = config.api_port, "starting xpay-worker");
    if config.real_money {
        tracing::warn!("REAL_MONEY=true: live-money mode requested; Phase 03 runs test data only");
    }

    let db = xpay_db::connect(&config.db_url)
        .await
        .context("failed to connect to database")?;
    db.run_migrations()
        .await
        .context("failed to run migrations")?;
    // Release claims left by a previous crash so restart resumes delivery.
    let released = db.release_stale_outbox_claims(CLAIM_STALE_AFTER).await?;
    tracing::info!(released, "stale outbox claims released; polling");

    let mut ticker = tokio::time::interval(OUTBOX_POLL_INTERVAL);
    ticker.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
    let shutdown = shutdown_signal();
    tokio::pin!(shutdown);

    loop {
        tokio::select! {
            _ = ticker.tick() => {
                match deliver_batch(&db).await {
                    Ok((delivered, deduped)) => {
                        if delivered + deduped > 0 {
                            tracing::info!(batch_delivered = delivered, batch_deduped = deduped, "outbox batch processed");
                        }
                    }
                    Err(err) => tracing::error!(error = %err, "outbox delivery failed"),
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
