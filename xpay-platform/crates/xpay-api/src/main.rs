use anyhow::Context;
use xpay_domain::{Config, LogFormat};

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
        api_port = config.api_port,
        log_format = config.log_format.as_str(),
        real_money = config.real_money,
        "starting xpay-api"
    );
    if config.real_money {
        tracing::warn!("REAL_MONEY=true: live-money mode requested; Phase 02 runs test data only");
    } else {
        tracing::info!("real money disabled (demo/test data only)");
    }

    // Fail fast when the configured engine is unusable, then apply migrations
    // before serving any traffic.
    let db = xpay_db::connect(&config.db_url)
        .await
        .context("failed to connect to database")?;
    db.run_migrations()
        .await
        .context("failed to run migrations")?;
    tracing::info!("migrations applied");

    let listener = tokio::net::TcpListener::bind(("0.0.0.0", config.api_port))
        .await
        .with_context(|| format!("failed to bind 0.0.0.0:{}", config.api_port))?;
    tracing::info!(addr = %listener.local_addr()?, "xpay-api listening");

    let app = xpay_api::app(db);
    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await
        .context("server terminated with an error")?;

    tracing::info!("xpay-api shut down cleanly");
    Ok(())
}
