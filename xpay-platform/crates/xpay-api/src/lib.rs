//! Axum HTTP API for the xPay platform (Phase 02 infrastructure skeleton).
//!
//! Routes:
//! * `GET /health` → `200 {"status":"ok"}` (liveness, no dependencies)
//! * `GET /ready`  → `200` when `SELECT 1` succeeds against `DB_URL`,
//!   otherwise `503` (readiness)

use axum::{
    extract::{Json, State},
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::get,
    Router,
};
use serde_json::json;
use xpay_db::Database;

/// Shared application state.
#[derive(Clone)]
pub struct AppState {
    pub db: Database,
}

/// Build the application router around a database handle.
pub fn app(db: Database) -> Router {
    Router::new()
        .route("/health", get(health))
        .route("/ready", get(ready))
        .with_state(AppState { db })
}

/// Liveness probe: always 200, touches no dependencies.
async fn health() -> Json<serde_json::Value> {
    Json(json!({ "status": "ok" }))
}

/// Readiness probe: 200 only when a `SELECT 1` round-trip succeeds.
async fn ready(State(state): State<AppState>) -> Response {
    match state.db.ping().await {
        Ok(()) => (StatusCode::OK, Json(json!({ "status": "ready" }))).into_response(),
        Err(err) => {
            tracing::warn!(error = %err, "readiness check failed");
            (
                StatusCode::SERVICE_UNAVAILABLE,
                Json(json!({ "status": "unavailable" })),
            )
                .into_response()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::Body;
    use axum::http::{Request, StatusCode};
    use tower::ServiceExt;

    /// Spin up a migrated SQLite database on a temp file.
    async fn test_app() -> (tempfile::TempDir, Router) {
        let dir = tempfile::tempdir().expect("tempdir");
        let url = format!("sqlite://{}/test.db?mode=rwc", dir.path().display());
        let db = xpay_db::connect(&url).await.expect("connect");
        db.run_migrations().await.expect("migrate");
        let app = app(db);
        (dir, app)
    }

    async fn get(app: Router, uri: &str) -> (StatusCode, String) {
        let response = app
            .oneshot(Request::builder().uri(uri).body(Body::empty()).unwrap())
            .await
            .expect("request");
        let status = response.status();
        let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
            .await
            .expect("body");
        let body = String::from_utf8(bytes.to_vec()).expect("utf-8");
        (status, body)
    }

    #[tokio::test]
    async fn health_returns_200_with_status_ok() {
        let (_dir, app) = test_app().await;
        let (status, body) = get(app, "/health").await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body, r#"{"status":"ok"}"#);
    }

    #[tokio::test]
    async fn ready_returns_200_when_database_answers_select_1() {
        let (_dir, app) = test_app().await;
        let (status, body) = get(app, "/ready").await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body, r#"{"status":"ready"}"#);
    }

    #[tokio::test]
    async fn ready_returns_503_when_database_is_unavailable() {
        let dir = tempfile::tempdir().expect("tempdir");
        let url = format!("sqlite://{}/gone.db?mode=rwc", dir.path().display());
        let db = xpay_db::connect(&url).await.expect("connect");
        db.run_migrations().await.expect("migrate");
        // Closing the pool makes every subsequent query fail, which is exactly
        // what /ready must report as 503.
        db.close().await;
        let app = app(db);

        let (status, body) = get(app, "/ready").await;
        assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
        assert_eq!(body, r#"{"status":"unavailable"}"#);
    }
}
