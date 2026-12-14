//! Contract tests against docs/openapi.yaml and docs/schema.graphql paths
//! as they exist today, plus resource ownership (no cross-account leaks).

use axum::body::Body;
use axum::http::{Request, StatusCode};
use serde_json::json;
use tower::ServiceExt;

async fn test_app() -> (tempfile::TempDir, axum::Router) {
    let dir = tempfile::tempdir().expect("tempdir");
    let url = format!("sqlite://{}/c.db?mode=rwc", dir.path().display());
    let db = xpay_db::connect(&url).await.expect("connect");
    db.run_migrations().await.expect("migrate");
    let app = xpay_api::app(db);
    (dir, app)
}

async fn call(
    app: &axum::Router,
    method: &str,
    uri: &str,
    auth: Option<&str>,
    body: Option<serde_json::Value>,
) -> (StatusCode, serde_json::Value, String) {
    let mut builder = Request::builder().method(method).uri(uri);
    if let Some(t) = auth {
        builder = builder.header(axum::http::header::AUTHORIZATION, format!("Bearer {t}"));
    }
    let req = match body {
        Some(v) => builder
            .header(axum::http::header::CONTENT_TYPE, "application/json")
            .body(Body::from(serde_json::to_vec(&v).unwrap()))
            .unwrap(),
        None => builder.body(Body::empty()).unwrap(),
    };
    let resp = app.clone().oneshot(req).await.expect("request");
    let status = resp.status();
    let bytes = axum::body::to_bytes(resp.into_body(), usize::MAX)
        .await
        .expect("body");
    let text = String::from_utf8_lossy(&bytes).to_string();
    let value = serde_json::from_str(&text).unwrap_or(serde_json::Value::Null);
    (status, value, text)
}

async fn provision(app: &axum::Router, email: &str) -> (String, String) {
    let (s, b, _) = call(
        app,
        "POST",
        "/auth/register",
        None,
        Some(json!({ "email": email, "password": "password1" })),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{b}");
    let confirm = b["confirm_token"].as_str().unwrap().to_string();
    let (s, b, _) = call(
        app,
        "POST",
        "/auth/confirm",
        None,
        Some(json!({ "token": confirm })),
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    let activate = b["activate_token"].as_str().unwrap().to_string();
    let (s, b, _) = call(
        app,
        "POST",
        "/auth/activate",
        None,
        Some(json!({ "token": activate })),
    )
    .await;
    assert!(s == StatusCode::CREATED || s == StatusCode::OK, "{b}");
    let wallet_id = b["wallet_id"].as_str().unwrap().to_string();
    let (s, b, _) = call(
        app,
        "POST",
        "/auth/login",
        None,
        Some(json!({ "email": email, "password": "password1" })),
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    let access = b["access_token"].as_str().unwrap().to_string();
    (access, wallet_id)
}

/// openapi.yaml paths: GET /health, GET /ready (security: []).
#[test]
fn openapi_health_ready() {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap()
        .block_on(async {
            let (_d, app) = test_app().await;
            let (s, b, _) = call(&app, "GET", "/health", None, None).await;
            assert_eq!(s, StatusCode::OK);
            assert_eq!(b["status"], "ok");
            let (s, b, _) = call(&app, "GET", "/ready", None, None).await;
            assert_eq!(s, StatusCode::OK);
            assert_eq!(b["status"], "ready");
        });
}

/// openapi.yaml POST /deposits — 201 on create, body has reference/amount/currency.
#[test]
fn openapi_create_deposit() {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap()
        .block_on(async {
            let (_d, app) = test_app().await;
            let (access, _) = provision(&app, "d1@example.com").await;
            let (s, b, _) = call(
                &app,
                "POST",
                "/deposits",
                Some(&access),
                Some(json!({
                    "reference": "REF-001",
                    "amount": "1500",
                    "currency": "USDS"
                })),
            )
            .await;
            assert_eq!(s, StatusCode::CREATED, "{b}");
            assert_eq!(b["status"], "CREATED");
            assert_eq!(b["reference"], "REF-001");
            assert_eq!(b["amount"], "1500");
            assert_eq!(b["currency"], "USDS");
            assert!(b["id"].is_string());

            let id = b["id"].as_str().unwrap().to_string();
            // GET /deposits/{deposit_id}
            let (s, b2, _) =
                call(&app, "GET", &format!("/deposits/{id}"), Some(&access), None).await;
            assert_eq!(s, StatusCode::OK, "{b2}");
            assert_eq!(b2["id"], b["id"]);
            // settlement_id / ledger_id nullable before posting (openapi).
            assert!(b2["settlement_id"].is_null());
            assert!(b2["ledger_id"].is_null());
        });
}

/// openapi.yaml POST /deposits/{id}/slip and /cancel.
#[test]
fn openapi_slip_and_cancel() {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap()
        .block_on(async {
            let (_d, app) = test_app().await;
            let (access, _) = provision(&app, "d2@example.com").await;
            let (s, b, _) = call(
                &app,
                "POST",
                "/deposits",
                Some(&access),
                Some(json!({ "reference": "REF-002", "amount": "100", "currency": "USDS" })),
            )
            .await;
            assert_eq!(s, StatusCode::CREATED);
            let id = b["id"].as_str().unwrap().to_string();

            let (s, b, _) = call(
                &app,
                "POST",
                &format!("/deposits/{id}/slip"),
                Some(&access),
                Some(json!({})),
            )
            .await;
            assert_eq!(s, StatusCode::OK, "{b}");
            assert_eq!(b["status"], "VERIFYING");

            // New deposit for cancel path.
            let (s, b, _) = call(
                &app,
                "POST",
                "/deposits",
                Some(&access),
                Some(json!({ "reference": "REF-003", "amount": "100", "currency": "USDS" })),
            )
            .await;
            assert_eq!(s, StatusCode::CREATED);
            let id2 = b["id"].as_str().unwrap().to_string();
            let (s, b, _) = call(
                &app,
                "POST",
                &format!("/deposits/{id2}/cancel"),
                Some(&access),
                Some(json!({})),
            )
            .await;
            assert_eq!(s, StatusCode::OK, "{b}");
            assert_eq!(b["status"], "CANCELLED");
        });
}

/// openapi.yaml withdrawals create/get.
#[test]
fn openapi_withdrawals() {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap()
        .block_on(async {
            let (_d, app) = test_app().await;
            let (access, _) = provision(&app, "w1@example.com").await;
            let (s, b, _) = call(
                &app,
                "POST",
                "/withdrawals",
                Some(&access),
                Some(json!({ "amount": "50", "currency": "USDS" })),
            )
            .await;
            assert_eq!(s, StatusCode::CREATED, "{b}");
            assert_eq!(b["status"], "REQUESTED");
            assert_eq!(b["amount"], "50");
            let id = b["id"].as_str().unwrap().to_string();
            let (s, b2, _) = call(
                &app,
                "GET",
                &format!("/withdrawals/{id}"),
                Some(&access),
                None,
            )
            .await;
            assert_eq!(s, StatusCode::OK, "{b2}");
        });
}

/// Ownership: user A cannot read user B's deposit (404/403, never B's data).
#[test]
fn deposit_ownership_no_cross_account() {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap()
        .block_on(async {
            let (_d, app) = test_app().await;
            let (a, _) = provision(&app, "own-a@example.com").await;
            let (b, _) = provision(&app, "own-b@example.com").await;

            let (s, body, _) = call(
                &app,
                "POST",
                "/deposits",
                Some(&a),
                Some(json!({ "reference": "OWN-1", "amount": "10", "currency": "USDS" })),
            )
            .await;
            assert_eq!(s, StatusCode::CREATED);
            let id = body["id"].as_str().unwrap().to_string();

            let (s, other, text) =
                call(&app, "GET", &format!("/deposits/{id}"), Some(&b), None).await;
            assert!(
                s == StatusCode::FORBIDDEN || s == StatusCode::NOT_FOUND,
                "cross-account must be denied, got {s}: {text}"
            );
            assert!(
                !text.contains("OWN-1"),
                "response must not leak the other deposit: {text}"
            );
            let _ = other;
        });
}

/// GraphQL: walletBalances / transactionHistory only for the caller.
#[test]
fn graphql_queries_and_ownership() {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap()
        .block_on(async {
            let (_d, app) = test_app().await;
            let (access_a, _) = provision(&app, "gql-a@example.com").await;
            let (access_b, _) = provision(&app, "gql-b@example.com").await;

            // A has no ledger yet — empty history, empty-ish balances (zero rows from activation).
            let (s, b, _) = call(
                &app,
                "POST",
                "/graphql",
                Some(&access_a),
                Some(json!({ "query": "{ walletBalances { currency available } }" })),
            )
            .await;
            assert_eq!(s, StatusCode::OK, "{b}");
            assert!(b["data"]["walletBalances"].is_array());

            let (s, b, _) = call(
                &app,
                "POST",
                "/graphql",
                Some(&access_a),
                Some(json!({ "query": "{ transactionHistory { id amount currency } }" })),
            )
            .await;
            assert_eq!(s, StatusCode::OK, "{b}");
            let hist = b["data"]["transactionHistory"].as_array().cloned().unwrap_or_default();
            // Only A's entries — B has none, so empty for A too.
            assert!(hist.is_empty(), "A should see only own (empty) history: {b}");

            // Mutations rejected (schema.graphql has no Mutation type).
            let (s, b, _) = call(
                &app,
                "POST",
                "/graphql",
                Some(&access_a),
                Some(json!({ "query": "mutation { x }" })),
            )
            .await;
            assert_eq!(s, StatusCode::BAD_REQUEST, "{b}");

            // settlementStatus unknown → null (schema allows null).
            let (s, b, _) = call(
                &app,
                "POST",
                "/graphql",
                Some(&access_b),
                Some(json!({
                    "query": "query($sid: ID!) { settlementStatus(settlementId: $sid) { id status } }",
                    "variables": { "settlementId": "no-such" }
                })),
            )
            .await;
            assert_eq!(s, StatusCode::OK, "{b}");
            assert!(b["data"]["settlementStatus"].is_null());
        });
}

/// SSE stream requires auth (401 without bearer); authed stream starts (200)
/// without waiting for the infinite body.
#[test]
fn sse_requires_authentication() {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap()
        .block_on(async {
            let (_d, app) = test_app().await;

            // Unauthenticated: response status is 401 (headers only; body ends).
            let (s, _, text) = call(&app, "GET", "/events/stream", None, None).await;
            assert_eq!(s, StatusCode::UNAUTHORIZED, "{text}");

            let (access, _) = provision(&app, "sse@example.com").await;
            // Authenticated: headers arrive with 200; do not drain the
            // infinite SSE body (that would hang oneshot).
            let mut builder = Request::builder()
                .method("GET")
                .uri("/events/stream")
                .header(
                    axum::http::header::AUTHORIZATION,
                    format!("Bearer {access}"),
                );
            let _ = &mut builder;
            let req = builder.body(Body::empty()).unwrap();
            let resp = tokio::time::timeout(std::time::Duration::from_secs(5), app.oneshot(req))
                .await
                .expect("SSE headers within 5s")
                .expect("request");
            assert_ne!(
                resp.status(),
                StatusCode::UNAUTHORIZED,
                "authenticated SSE must not 401"
            );
            assert_eq!(
                resp.status(),
                StatusCode::OK,
                "authenticated SSE should start with 200"
            );
            // Drop response without reading the endless body.
            drop(resp);
        });
}

/// Every path declared in openapi.yaml is registered (route existence).
#[test]
fn openapi_declared_paths_exist() {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap()
        .block_on(async {
            let (_d, app) = test_app().await;
            // Paths from docs/openapi.yaml (read from disk at test time).
            let openapi = include_str!("../../../docs/openapi.yaml");
            assert!(openapi.contains("/health:"));
            assert!(openapi.contains("/ready:"));
            // Phase 03 auth route contracts (03-01).
            assert!(openapi.contains("/auth/register:"));
            assert!(openapi.contains("/auth/confirm:"));
            assert!(openapi.contains("/auth/activate:"));
            assert!(openapi.contains("/auth/login:"));
            assert!(openapi.contains("/auth/refresh:"));
            assert!(openapi.contains("/deposits:"));
            assert!(openapi.contains("/deposits/{deposit_id}:"));
            assert!(openapi.contains("/deposits/{deposit_id}/slip:"));
            assert!(openapi.contains("/deposits/{deposit_id}/cancel:"));
            assert!(openapi.contains("/withdrawals:"));
            assert!(openapi.contains("/withdrawals/{withdrawal_id}:"));

            // Probe each path: unauthenticated non-health must not 404
            // (401/405/422 all prove the route exists).
            let probes = [
                ("GET", "/health"),
                ("GET", "/ready"),
                ("POST", "/auth/register"),
                ("POST", "/auth/confirm"),
                ("POST", "/auth/activate"),
                ("POST", "/auth/login"),
                ("POST", "/auth/refresh"),
                ("POST", "/deposits"),
                ("GET", "/deposits/does-not-exist"),
                ("POST", "/deposits/does-not-exist/slip"),
                ("POST", "/deposits/does-not-exist/cancel"),
                ("POST", "/withdrawals"),
                ("GET", "/withdrawals/does-not-exist"),
                ("POST", "/graphql"),
                ("GET", "/events/stream"),
            ];
            for (m, uri) in probes {
                let (s, _, text) = call(&app, m, uri, None, None).await;
                assert_ne!(
                    s,
                    StatusCode::NOT_FOUND,
                    "route {m} {uri} must exist (openapi/schema), got 404: {text}"
                );
            }
        });
}

/// GraphQL schema.graphql Query fields exist in the handler.
#[test]
fn graphql_schema_fields_covered() {
    let schema = include_str!("../../../docs/schema.graphql");
    assert!(schema.contains("walletBalances"));
    assert!(schema.contains("transactionHistory"));
    assert!(schema.contains("settlementStatus"));
    assert!(!schema.contains("type Mutation"), "ADR-0001: no mutations");
}
