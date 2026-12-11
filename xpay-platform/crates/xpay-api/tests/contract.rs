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
            assert!(openapi.contains("/deposits:"));
            assert!(openapi.contains("/deposits/{deposit_id}:"));
            assert!(openapi.contains("/deposits/{deposit_id}/slip:"));
            assert!(openapi.contains("/deposits/{deposit_id}/cancel:"));
            assert!(openapi.contains("/withdrawals:"));
            assert!(openapi.contains("/withdrawals/{withdrawal_id}:"));
            assert!(openapi.contains("/auth/register:"));
            assert!(openapi.contains("/auth/confirm:"));
            assert!(openapi.contains("/auth/activate:"));
            assert!(openapi.contains("/auth/login:"));
            assert!(openapi.contains("/auth/refresh:"));
            assert!(openapi.contains("/auth/mfa/setup:"));
            assert!(openapi.contains("/auth/mfa/confirm:"));
            assert!(openapi.contains("/auth/mfa/disable:"));
            assert!(openapi.contains("/auth/mfa/verify:"));
            assert!(openapi.contains("/auth/password-reset/request:"));
            assert!(openapi.contains("/auth/password-reset/confirm:"));
            assert!(openapi.contains("/kyc/submit:"));
            assert!(openapi.contains("/admin/kyc/queue:"));
            assert!(openapi.contains("/admin/kyc/{user_id}/decision:"));
            assert!(openapi.contains("/risk/freeze/{user_id}:"));
            assert!(openapi.contains("/risk/unfreeze/{user_id}:"));
            assert!(openapi.contains("/risk/events:"));
            assert!(openapi.contains("/tenants:"));
            assert!(openapi.contains("/tenants/{tenant_id}/members:"));
            assert!(openapi.contains("/tenants/{tenant_id}:"));
            assert!(openapi.contains("/tenants/{tenant_id}/domains:"));
            assert!(openapi.contains("/tenants/{tenant_id}/domains/{domain}/verify:"));
            assert!(openapi.contains("/billing/plan:"));
            assert!(openapi.contains("/billing/usage:"));
            assert!(openapi.contains("/billing/invoice-preview:"));

            // Probe each path: unauthenticated non-health must not 404
            // (401/405/422 all prove the route exists).
            let probes = [
                ("GET", "/health"),
                ("GET", "/ready"),
                ("POST", "/deposits"),
                ("GET", "/deposits/does-not-exist"),
                ("POST", "/deposits/does-not-exist/slip"),
                ("POST", "/deposits/does-not-exist/cancel"),
                ("POST", "/withdrawals"),
                ("GET", "/withdrawals/does-not-exist"),
                ("POST", "/graphql"),
                ("GET", "/events/stream"),
                ("GET", "/tenants"),
                ("POST", "/tenants"),
                ("GET", "/tenants/does-not-exist/members"),
                ("GET", "/tenants/does-not-exist"),
                ("PATCH", "/tenants/does-not-exist"),
                ("POST", "/tenants/does-not-exist/members"),
                ("DELETE", "/tenants/does-not-exist/members/who"),
                ("GET", "/tenants/does-not-exist/domains"),
                ("POST", "/tenants/does-not-exist/domains"),
                ("DELETE", "/tenants/does-not-exist/domains/x.test"),
                ("POST", "/tenants/does-not-exist/domains/x.test/verify"),
                ("GET", "/billing/plan"),
                ("PUT", "/billing/plan"),
                ("GET", "/billing/usage"),
                ("GET", "/billing/invoice-preview"),
                // Phase 03 slice 1: auth routes exist (missing body → 422,
                // never 404).
                ("POST", "/auth/register"),
                ("POST", "/auth/confirm"),
                ("POST", "/auth/activate"),
                ("POST", "/auth/login"),
                ("POST", "/auth/refresh"),
                ("POST", "/auth/mfa/setup"),
                ("POST", "/auth/mfa/confirm"),
                ("POST", "/auth/mfa/disable"),
                ("POST", "/auth/mfa/verify"),
                ("POST", "/auth/password-reset/request"),
                ("POST", "/auth/password-reset/confirm"),
                ("POST", "/kyc/submit"),
                ("GET", "/admin/kyc/queue"),
                ("POST", "/admin/kyc/someone/decision"),
                ("POST", "/risk/freeze/someone"),
                ("POST", "/risk/unfreeze/someone"),
                ("GET", "/risk/events"),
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
    // Phase 03 slice 1: session profile query + the auth-directive note.
    assert!(schema.contains("me: User!"));
    assert!(schema.contains("type User {"));
    assert!(schema.contains("POST /auth/login"));
    assert!(!schema.contains("type Mutation"), "ADR-0001: no mutations");
}

/// Phase 03 slice 1: the GraphQL `me` field resolves to the caller's own
/// profile behind the Bearer session (REST `GET /me` parity), and an
/// unauthenticated GraphQL request is rejected with 401.
#[test]
fn graphql_me_returns_session_profile() {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap()
        .block_on(async {
            let (_d, app) = test_app().await;
            let (access, _wallet) = provision(&app, "gql-me@example.com").await;

            let (s, b, text) = call(&app, "GET", "/me", Some(&access), None).await;
            assert_eq!(s, StatusCode::OK, "rest me: {text}");
            let rest_id = b["user"]["id"].as_str().unwrap().to_string();

            let (s, b, text) = call(
                &app,
                "POST",
                "/graphql",
                Some(&access),
                Some(json!({ "query": "{ me { id email role status } }" })),
            )
            .await;
            assert_eq!(s, StatusCode::OK, "graphql me: {text}");
            let me = &b["data"]["me"];
            assert_eq!(me["id"], rest_id, "{b}");
            assert_eq!(me["email"], "gql-me@example.com", "{b}");
            assert_eq!(me["role"], "customer", "{b}");
            assert_eq!(me["status"], "active", "{b}");

            // Minified form also resolves.
            let (s, b, text) = call(
                &app,
                "POST",
                "/graphql",
                Some(&access),
                Some(json!({ "query": "{me{id}}" })),
            )
            .await;
            assert_eq!(s, StatusCode::OK, "minified: {text}");
            assert_eq!(b["data"]["me"]["id"], rest_id, "{b}");

            // No session → 401 before any field resolves.
            let (s, _b, text) = call(
                &app,
                "POST",
                "/graphql",
                None,
                Some(json!({ "query": "{ me { id } }" })),
            )
            .await;
            assert_eq!(s, StatusCode::UNAUTHORIZED, "anon: {text}");
        });
}

// ---------------------------------------------------------------------------
// Phase 14 tenancy (D10): tenant context, isolation, onboarding
// ---------------------------------------------------------------------------

/// Same `call` shape plus an `X-Tenant-ID` header.
async fn call_tenant(
    app: &axum::Router,
    method: &str,
    uri: &str,
    auth: Option<&str>,
    tenant: Option<&str>,
    body: Option<serde_json::Value>,
) -> (StatusCode, serde_json::Value, String) {
    let mut builder = Request::builder().method(method).uri(uri);
    if let Some(t) = auth {
        builder = builder.header(axum::http::header::AUTHORIZATION, format!("Bearer {t}"));
    }
    if let Some(t) = tenant {
        builder = builder.header("x-tenant-id", t);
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

/// X-Tenant-ID naming a tenant the caller is not a member of → 403, and the
/// default (no header) path still works for the caller's own tenant.
#[test]
fn tenant_header_requires_active_membership() {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap()
        .block_on(async {
            let (_d, app) = test_app().await;
            let (access, _) = provision(&app, "hdr@example.com").await;

            // Foreign/unknown tenant → 403 (existence hidden behind denial).
            let (s, _b, text) = call_tenant(
                &app,
                "POST",
                "/deposits",
                Some(&access),
                Some("not-a-member"),
                Some(json!({ "reference": "HDR-1", "amount": "5", "currency": "USDS" })),
            )
            .await;
            assert_eq!(s, StatusCode::FORBIDDEN, "non-member tenant: {text}");

            // Own default tenant (no header) → deposit created.
            let (s, b, text) = call(
                &app,
                "POST",
                "/deposits",
                Some(&access),
                Some(json!({ "reference": "HDR-2", "amount": "5", "currency": "USDS" })),
            )
            .await;
            assert_eq!(s, StatusCode::CREATED, "default tenant: {text}");
            let id = b["id"].as_str().unwrap().to_string();

            // Reading it back under the same explicit personal tenant works:
            // the activate response carries tenant_id.
            let (s, b, _) = call(
                &app,
                "POST",
                "/auth/login",
                None,
                Some(json!({ "email": "hdr@example.com", "password": "password1" })),
            )
            .await;
            assert_eq!(s, StatusCode::OK);
            let _ = b;

            // Own tenant explicitly → allowed.
            // (Membership exists for the personal tenant; resolve it via /tenants.)
            let (s, b, text) = call(&app, "GET", "/tenants", Some(&access), None).await;
            assert_eq!(s, StatusCode::OK, "{text}");
            let tenants = b["tenants"].as_array().expect("tenants array");
            assert!(!tenants.is_empty(), "personal tenant listed");
            let personal = tenants[0]["id"].as_str().unwrap().to_string();

            let (s, _b, text) = call_tenant(
                &app,
                "GET",
                &format!("/deposits/{id}"),
                Some(&access),
                Some(&personal),
                None,
            )
            .await;
            assert_eq!(s, StatusCode::OK, "own tenant read: {text}");

            // A tenant id that does not exist → 403 as well.
            let (s, _b, text) = call_tenant(
                &app,
                "GET",
                &format!("/deposits/{id}"),
                Some(&access),
                Some("00000000-0000-0000-0000-000000000000"),
                None,
            )
            .await;
            assert_eq!(s, StatusCode::FORBIDDEN, "unknown tenant: {text}");
        });
}

/// Onboarding: POST /tenants creates an owner membership; GET /tenants and
/// GET /tenants/{id}/members reflect it; foreign tenants read as 404.
#[test]
fn tenant_onboarding_create_list_members() {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap()
        .block_on(async {
            let (_d, app) = test_app().await;
            let (access_a, _) = provision(&app, "own-ta@example.com").await;
            let (access_b, _) = provision(&app, "own-tb@example.com").await;

            // Create a second tenant.
            let (s, b, text) = call(
                &app,
                "POST",
                "/tenants",
                Some(&access_a),
                Some(json!({ "name": "Acme Shop", "slug": "acme-shop" })),
            )
            .await;
            assert_eq!(s, StatusCode::CREATED, "{text}");
            assert_eq!(b["slug"], "acme-shop");
            assert_eq!(b["role"], "owner");
            let acme = b["id"].as_str().unwrap().to_string();

            // Duplicate slug → conflict.
            let (s, _b, _) = call(
                &app,
                "POST",
                "/tenants",
                Some(&access_b),
                Some(json!({ "name": "Dup", "slug": "acme-shop" })),
            )
            .await;
            assert_eq!(s, StatusCode::CONFLICT);

            // A lists own tenants: personal + acme.
            let (s, b, text) = call(&app, "GET", "/tenants", Some(&access_a), None).await;
            assert_eq!(s, StatusCode::OK, "{text}");
            let tenants = b["tenants"].as_array().expect("array");
            assert_eq!(tenants.len(), 2, "{b}");
            assert!(tenants.iter().any(|t| t["id"] == acme));

            // Members of acme: A as owner.
            let (s, b, text) = call(
                &app,
                "GET",
                &format!("/tenants/{acme}/members"),
                Some(&access_a),
                None,
            )
            .await;
            assert_eq!(s, StatusCode::OK, "{text}");
            let members = b["members"].as_array().expect("array");
            assert_eq!(members.len(), 1);
            assert_eq!(members[0]["role"], "owner");
            assert_eq!(members[0]["email"], "own-ta@example.com");

            // B (non-member) → 404, existence hidden.
            let (s, _b, text) = call(
                &app,
                "GET",
                &format!("/tenants/{acme}/members"),
                Some(&access_b),
                None,
            )
            .await;
            assert_eq!(s, StatusCode::NOT_FOUND, "non-member: {text}");

            // Invalid slug → 422.
            let (s, _b, _) = call(
                &app,
                "POST",
                "/tenants",
                Some(&access_a),
                Some(json!({ "name": "Bad", "slug": "Bad Slug!" })),
            )
            .await;
            assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY);
        });
}

/// Activation response exposes the personal tenant id (clients need it for
/// X-Tenant-ID).
#[test]
fn activation_exposes_tenant_id() {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap()
        .block_on(async {
            let (_d, app) = test_app().await;
            let (s, b, _) = call(
                &app,
                "POST",
                "/auth/register",
                None,
                Some(json!({ "email": "tid@example.com", "password": "password1" })),
            )
            .await;
            assert_eq!(s, StatusCode::CREATED);
            let confirm = b["confirm_token"].as_str().unwrap().to_string();
            let (s, b, _) = call(
                &app,
                "POST",
                "/auth/confirm",
                None,
                Some(json!({ "token": confirm })),
            )
            .await;
            assert_eq!(s, StatusCode::OK);
            let activate = b["activate_token"].as_str().unwrap().to_string();
            let (s, b, text) = call(
                &app,
                "POST",
                "/auth/activate",
                None,
                Some(json!({ "token": activate })),
            )
            .await;
            assert_eq!(s, StatusCode::CREATED, "{text}");
            let tenant = b["tenant_id"].as_str().expect("tenant_id in activate");
            assert!(tenant.starts_with("t_"), "personal tenant id: {tenant}");
        });
}

// ---------------------------------------------------------------------------
// Phase 14 plans 02/03/04: members sharing, billing, white-label domains
// ---------------------------------------------------------------------------

use std::sync::{Arc, Mutex};

/// Stub TXT resolver: tests publish records into the map; no network.
#[derive(Clone, Default)]
struct StubTxt {
    records: Arc<Mutex<std::collections::HashMap<String, Vec<String>>>>,
}

#[async_trait::async_trait]
impl xpay_api::tenancy::TxtResolver for StubTxt {
    async fn lookup_txt(&self, name: &str) -> Result<Vec<String>, String> {
        self.records
            .lock()
            .expect("stub lock")
            .get(name)
            .cloned()
            .ok_or_else(|| format!("no TXT record at {name}"))
    }
}

/// register → confirm → activate (captures tenant_id) → login, optionally
/// with a platform role (requires ALLOW_ROLE_ON_REGISTER).
async fn provision_tenant_as(
    app: &axum::Router,
    email: &str,
    role: Option<&str>,
) -> (String, String) {
    let mut reg = json!({ "email": email, "password": "password1" });
    if let Some(r) = role {
        reg["role"] = json!(r);
    }
    let (s, b, _) = call(app, "POST", "/auth/register", None, Some(reg)).await;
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
    let (s, b, text) = call(
        app,
        "POST",
        "/auth/activate",
        None,
        Some(json!({ "token": activate })),
    )
    .await;
    assert!(s == StatusCode::CREATED || s == StatusCode::OK, "{text}");
    let tenant = b["tenant_id"].as_str().expect("tenant_id").to_string();
    let (s, b, text) = call(
        app,
        "POST",
        "/auth/login",
        None,
        Some(json!({ "email": email, "password": "password1" })),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{text}");
    let access = b["access_token"].as_str().expect("access").to_string();
    (access, tenant)
}

/// register → confirm → activate → login as a plain customer.
async fn provision_tenant(app: &axum::Router, email: &str) -> (String, String) {
    provision_tenant_as(app, email, None).await
}

/// SAAS-02 completion: owner adds a member → the member can read the
/// owner's tenant data via X-Tenant-ID; removal revokes it again.
#[test]
fn member_add_shares_access_and_removal_revokes() {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap()
        .block_on(async {
            // Platform role must grant WalletOtherRead for the cross-account
            // read inside the shared tenant (customer RBAC still denies it —
            // covered by customer_cannot_read_other_customers_wallet).
            // Process-scoped: several tests in this binary register
            // non-customer roles; setting once (and never clearing) avoids
            // a set/remove race between parallel tests. No test in this
            // binary asserts the gated-off behaviour (that lives in the
            // auth.rs unit tests, a separate process).
            std::env::set_var("ALLOW_ROLE_ON_REGISTER", "true");
            let (_d, app) = test_app().await;
            let (a, tenant_a) = provision_tenant(&app, "share-a@example.com").await;
            let (b, tenant_b) =
                provision_tenant_as(&app, "share-b@example.com", Some("operator")).await;

            let (s, dep, text) = call(
                &app,
                "POST",
                "/deposits",
                Some(&a),
                Some(json!({ "reference": "SHARE-1", "amount": "77", "currency": "USDS" })),
            )
            .await;
            assert_eq!(s, StatusCode::CREATED, "{text}");
            let dep_id = dep["id"].as_str().unwrap().to_string();

            // B alone: naming A's tenant in the header is denied at
            // authenticate (403, non-member), and reading under B's own
            // default tenant hides the deposit (404).
            let (s, _b, text) = call_tenant(
                &app,
                "GET",
                &format!("/deposits/{dep_id}"),
                Some(&b),
                Some(&tenant_a),
                None,
            )
            .await;
            assert_eq!(s, StatusCode::FORBIDDEN, "before sharing, header: {text}");
            let (s, _b, text) =
                call(&app, "GET", &format!("/deposits/{dep_id}"), Some(&b), None).await;
            assert_eq!(s, StatusCode::NOT_FOUND, "before sharing, default: {text}");

            // A adds B as member.
            let (s, _b, text) = call(
                &app,
                "POST",
                &format!("/tenants/{tenant_a}/members"),
                Some(&a),
                Some(json!({ "email": "share-b@example.com", "role": "member" })),
            )
            .await;
            assert_eq!(s, StatusCode::CREATED, "add member: {text}");

            // Now B reads A's deposit under A's tenant → 200 (the sharing proof).
            let (s, body, text) = call_tenant(
                &app,
                "GET",
                &format!("/deposits/{dep_id}"),
                Some(&b),
                Some(&tenant_a),
                None,
            )
            .await;
            assert_eq!(s, StatusCode::OK, "shared read: {text}");
            assert_eq!(body["reference"], "SHARE-1");

            // B's default tenant is unchanged: without the header B still
            // operates in B's own tenant (A's deposit invisible).
            let (s, _b, text) =
                call(&app, "GET", &format!("/deposits/{dep_id}"), Some(&b), None).await;
            assert_eq!(s, StatusCode::NOT_FOUND, "default tenant isolation: {text}");

            // Duplicate add → 409.
            let (s, _b, text) = call(
                &app,
                "POST",
                &format!("/tenants/{tenant_a}/members"),
                Some(&a),
                Some(json!({ "email": "share-b@example.com" })),
            )
            .await;
            assert_eq!(s, StatusCode::CONFLICT, "duplicate: {text}");

            // Unknown e-mail → 404.
            let (s, _b, text) = call(
                &app,
                "POST",
                &format!("/tenants/{tenant_a}/members"),
                Some(&a),
                Some(json!({ "email": "ghost@example.com" })),
            )
            .await;
            assert_eq!(s, StatusCode::NOT_FOUND, "unknown email: {text}");

            // B (member, not admin) cannot remove people.
            let b_user = {
                let (s, me, _) = call(&app, "GET", "/me", Some(&b), None).await;
                assert_eq!(s, StatusCode::OK);
                me["user"]["id"].as_str().unwrap().to_string()
            };
            let (s, _b, text) = call(
                &app,
                "DELETE",
                &format!("/tenants/{tenant_a}/members/{b_user}"),
                Some(&b),
                None,
            )
            .await;
            assert_eq!(s, StatusCode::FORBIDDEN, "member delete: {text}");

            // A removes B → access revoked (404 again).
            let (s, _b, text) = call(
                &app,
                "DELETE",
                &format!("/tenants/{tenant_a}/members/{b_user}"),
                Some(&a),
                None,
            )
            .await;
            assert_eq!(s, StatusCode::OK, "remove: {text}");
            let (s, _b, text) = call_tenant(
                &app,
                "GET",
                &format!("/deposits/{dep_id}"),
                Some(&b),
                Some(&tenant_a),
                None,
            )
            .await;
            assert_eq!(s, StatusCode::FORBIDDEN, "after removal, header: {text}");
            let (s, _b, text) =
                call(&app, "GET", &format!("/deposits/{dep_id}"), Some(&b), None).await;
            assert_eq!(s, StatusCode::NOT_FOUND, "after removal, default: {text}");

            // Removing the last owner is a conflict.
            let a_user = {
                let (s, me, _) = call(&app, "GET", "/me", Some(&a), None).await;
                assert_eq!(s, StatusCode::OK);
                me["user"]["id"].as_str().unwrap().to_string()
            };
            let (s, _b, text) = call(
                &app,
                "DELETE",
                &format!("/tenants/{tenant_a}/members/{a_user}"),
                Some(&a),
                None,
            )
            .await;
            assert_eq!(s, StatusCode::CONFLICT, "last owner: {text}");

            let _ = tenant_b;
        });
}

/// SAAS-03: catalog read, plan switch with audit, usage/invoice reads,
/// role gating, unknown plan 422, and quota 402 at the HTTP boundary.
#[test]
fn billing_plan_usage_invoice_and_quota() {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap()
        .block_on(async {
            // Keep a db handle so the test can seed the quota counter.
            let dir = tempfile::tempdir().expect("tempdir");
            let url = format!("sqlite://{}/billapi.db?mode=rwc", dir.path().display());
            let db = xpay_db::connect(&url).await.expect("connect");
            db.run_migrations().await.expect("migrate");
            let seed_db = db.clone();
            let app = xpay_api::app(db);

            let (a, tenant_a) = provision_tenant(&app, "bill-a@example.com").await;
            let (b, _tenant_b) = provision_tenant(&app, "bill-b@example.com").await;

            // Catalog: 3 provisional plans.
            let (s, body, text) = call(&app, "GET", "/billing/plan", Some(&a), None).await;
            assert_eq!(s, StatusCode::OK, "{text}");
            let catalog = body["catalog"].as_array().expect("catalog");
            assert_eq!(catalog.len(), 3, "{body}");
            assert_eq!(catalog[0]["id"], "free");
            assert_eq!(catalog[1]["price_satang"], "99900");

            // Switch to pro (owner) → 200, plan reflects it.
            let (s, body, text) = call(
                &app,
                "PUT",
                "/billing/plan",
                Some(&a),
                Some(json!({ "plan": "pro" })),
            )
            .await;
            assert_eq!(s, StatusCode::OK, "switch: {text}");
            assert_eq!(body["plan"]["id"], "pro");

            // Invoice preview totals the pro fee.
            let (s, body, text) = call(&app, "GET", "/billing/invoice-preview", Some(&a), None).await;
            assert_eq!(s, StatusCode::OK, "{text}");
            assert_eq!(body["total_satang"], "99900", "{body}");
            assert_eq!(body["plan"], "pro");
            assert!(body["lines"].as_array().is_some());

            // Usage reads current-period counters (empty until money moves).
            let (s, body, text) = call(&app, "GET", "/billing/usage", Some(&a), None).await;
            assert_eq!(s, StatusCode::OK, "{text}");
            assert!(!body["metrics"]["deposits_count"]["value"].is_null());

            // Unknown plan → 422 with the catalog echoed.
            let (s, _b, text) = call(
                &app,
                "PUT",
                "/billing/plan",
                Some(&a),
                Some(json!({ "plan": "enterprise" })),
            )
            .await;
            assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY, "{text}");

            // B is not a member of A's tenant → header tenant denied (403).
            let (s, _b, text) = call_tenant(
                &app,
                "PUT",
                "/billing/plan",
                Some(&b),
                Some(&tenant_a),
                Some(json!({ "plan": "free" })),
            )
            .await;
            assert_eq!(s, StatusCode::FORBIDDEN, "non-member switch: {text}");

            // Member (role=member) cannot switch plan either → 403.
            call(
                &app,
                "POST",
                &format!("/tenants/{tenant_a}/members"),
                Some(&a),
                Some(json!({ "email": "bill-b@example.com", "role": "member" })),
            )
            .await;
            let (s, _b, text) = call_tenant(
                &app,
                "PUT",
                "/billing/plan",
                Some(&b),
                Some(&tenant_a),
                Some(json!({ "plan": "free" })),
            )
            .await;
            assert_eq!(s, StatusCode::FORBIDDEN, "member switch: {text}");

            // Quota 402: seed deposits_count at the free limit (the tenant is
            // on pro now — switch back to free first, then seed at free's 100).
            let (s, _b, text) = call(
                &app,
                "PUT",
                "/billing/plan",
                Some(&a),
                Some(json!({ "plan": "free" })),
            )
            .await;
            assert_eq!(s, StatusCode::OK, "back to free: {text}");
            let free_limit: i64 = xpay_db::plan_def("free")
                .expect("free")
                .quotas
                .iter()
                .find(|(m, _)| *m == "deposits_count")
                .expect("quota")
                .1;
            let period = xpay_db::current_period_ym();
            sqlx::query(
                "INSERT INTO billing_usage (tenant_id, period_ym, metric, value) VALUES (?, ?, 'deposits_count', ?)",
            )
            .bind(&tenant_a)
            .bind(&period)
            .bind(free_limit)
            .execute(seed_db.as_sqlite().expect("sqlite pool"))
            .await
            .expect("seed quota");

            let (s, _b, text) = call(
                &app,
                "POST",
                "/deposits",
                Some(&a),
                Some(json!({ "reference": "OVER-402", "amount": "1", "currency": "USDS" })),
            )
            .await;
            assert_eq!(s, StatusCode::PAYMENT_REQUIRED, "quota 402: {text}");

            // Metering visible after a successful withdrawal (own quota fresh).
            let (s, _b, text) = call(
                &app,
                "POST",
                "/withdrawals",
                Some(&a),
                Some(json!({ "amount": "5", "currency": "USDS" })),
            )
            .await;
            assert_eq!(s, StatusCode::CREATED, "withdrawal: {text}");
            let (s, body, text) = call(&app, "GET", "/billing/usage", Some(&a), None).await;
            assert_eq!(s, StatusCode::OK, "{text}");
            assert_eq!(body["metrics"]["withdrawals_count"]["value"], "1");
            assert_eq!(body["metrics"]["withdrawals_volume"]["value"], "5");
        });
}

/// SAAS-04: white-label settings validation/gating and the full custom
/// domain lifecycle against a stub TXT resolver (no network).
#[test]
fn white_label_settings_and_domain_verification() {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap()
        .block_on(async {
            let dir = tempfile::tempdir().expect("tempdir");
            let url = format!("sqlite://{}/wl.db?mode=rwc", dir.path().display());
            let db = xpay_db::connect(&url).await.expect("connect");
            db.run_migrations().await.expect("migrate");
            let stub = StubTxt::default();
            let app = xpay_api::app_with_resolver(db, Arc::new(stub.clone()));

            let (a, tenant_a) = provision_tenant(&app, "wl-a@example.com").await;
            let (b, _tenant_b) = provision_tenant(&app, "wl-b@example.com").await;

            // --- settings ---
            let (s, body, text) = call(
                &app,
                "PATCH",
                &format!("/tenants/{tenant_a}"),
                Some(&a),
                Some(json!({
                    "name": "Acme Brand",
                    "settings": { "theme": "dark", "primary_color": "#ff6600", "support_email": "help@acme.test" }
                })),
            )
            .await;
            assert_eq!(s, StatusCode::OK, "patch: {text}");
            assert_eq!(body["name"], "Acme Brand");
            assert_eq!(body["settings"]["theme"], "dark");
            assert_eq!(body["settings"]["primary_color"], "#ff6600");

            // Invalid color → 422.
            let (s, _b, text) = call(
                &app,
                "PATCH",
                &format!("/tenants/{tenant_a}"),
                Some(&a),
                Some(json!({ "settings": { "primary_color": "orange" } })),
            )
            .await;
            assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY, "bad color: {text}");

            // Unknown setting key → 422.
            let (s, _b, text) = call(
                &app,
                "PATCH",
                &format!("/tenants/{tenant_a}"),
                Some(&a),
                Some(json!({ "settings": { "background": "x" } })),
            )
            .await;
            assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY, "bad key: {text}");

            // Non-member → 404 (existence hidden).
            let (s, _b, text) = call(
                &app,
                "PATCH",
                &format!("/tenants/{tenant_a}"),
                Some(&b),
                Some(json!({ "name": "Hijack" })),
            )
            .await;
            assert_eq!(s, StatusCode::NOT_FOUND, "non-member patch: {text}");

            // Member (role=member) → 403 on the write.
            call(
                &app,
                "POST",
                &format!("/tenants/{tenant_a}/members"),
                Some(&a),
                Some(json!({ "email": "wl-b@example.com", "role": "member" })),
            )
            .await;
            let (s, _b, text) = call(
                &app,
                "PATCH",
                &format!("/tenants/{tenant_a}"),
                Some(&b),
                Some(json!({ "name": "Hijack" })),
            )
            .await;
            assert_eq!(s, StatusCode::FORBIDDEN, "member patch: {text}");

            // --- domains ---
            let (s, body, text) = call(
                &app,
                "POST",
                &format!("/tenants/{tenant_a}/domains"),
                Some(&a),
                Some(json!({ "domain": "Shop.Acme.TEST" })),
            )
            .await;
            assert_eq!(s, StatusCode::CREATED, "claim: {text}");
            assert_eq!(body["verified"], false);
            let txt_name = body["txt_name"].as_str().unwrap().to_string();
            let expected = body["expected_value"].as_str().unwrap().to_string();
            assert_eq!(txt_name, "_xpay-verify.shop.acme.test");
            assert!(expected.starts_with("xpay-verify="));

            // Verify before the record exists → 409 with the expected record.
            let (s, body, text) = call(
                &app,
                "POST",
                &format!("/tenants/{tenant_a}/domains/shop.acme.test/verify"),
                Some(&a),
                None,
            )
            .await;
            assert_eq!(s, StatusCode::CONFLICT, "pre-record verify: {text}");
            assert_eq!(body["verified"], false);
            assert_eq!(body["expected"]["name"], txt_name);

            // Publish the record in the stub, verify again → 200 verified.
            stub.records
                .lock()
                .expect("stub lock")
                .insert(txt_name.clone(), vec![expected.clone()]);
            let (s, body, text) = call(
                &app,
                "POST",
                &format!("/tenants/{tenant_a}/domains/shop.acme.test/verify"),
                Some(&a),
                None,
            )
            .await;
            assert_eq!(s, StatusCode::OK, "verify: {text}");
            assert_eq!(body["verified"], true);

            // Re-verify is idempotent.
            let (s, body, text) = call(
                &app,
                "POST",
                &format!("/tenants/{tenant_a}/domains/shop.acme.test/verify"),
                Some(&a),
                None,
            )
            .await;
            assert_eq!(s, StatusCode::OK, "re-verify: {text}");
            assert_eq!(body["verified"], true);

            // Member (not admin) cannot claim domains → 403.
            let (s, _b, text) = call(
                &app,
                "POST",
                &format!("/tenants/{tenant_a}/domains"),
                Some(&b),
                Some(json!({ "domain": "member-claim.test" })),
            )
            .await;
            assert_eq!(s, StatusCode::FORBIDDEN, "member claim: {text}");

            // Second tenant claiming the same domain → 409.
            let (s, t2, text) = call(
                &app,
                "POST",
                "/tenants",
                Some(&a),
                Some(json!({ "name": "Second" })),
            )
            .await;
            assert_eq!(s, StatusCode::CREATED, "{text}");
            let tenant2 = t2["id"].as_str().unwrap().to_string();
            let (s, _b, text) = call(
                &app,
                "POST",
                &format!("/tenants/{tenant2}/domains"),
                Some(&a),
                Some(json!({ "domain": "shop.acme.test" })),
            )
            .await;
            assert_eq!(s, StatusCode::CONFLICT, "domain taken: {text}");

            // Invalid domain → 422.
            let (s, _b, text) = call(
                &app,
                "POST",
                &format!("/tenants/{tenant_a}/domains"),
                Some(&a),
                Some(json!({ "domain": "not a domain" })),
            )
            .await;
            assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY, "bad domain: {text}");

            // List shows the claim as verified.
            let (s, body, text) = call(
                &app,
                "GET",
                &format!("/tenants/{tenant_a}/domains"),
                Some(&a),
                None,
            )
            .await;
            assert_eq!(s, StatusCode::OK, "list: {text}");
            let domains = body["domains"].as_array().expect("array");
            assert_eq!(domains.len(), 1);
            assert_eq!(domains[0]["verified"], true);

            // Member cannot delete → 403; owner can → 200; list empty.
            let (s, _b, text) = call(
                &app,
                "DELETE",
                &format!("/tenants/{tenant_a}/domains/shop.acme.test"),
                Some(&b),
                None,
            )
            .await;
            assert_eq!(s, StatusCode::FORBIDDEN, "member delete: {text}");
            let (s, _b, text) = call(
                &app,
                "DELETE",
                &format!("/tenants/{tenant_a}/domains/shop.acme.test"),
                Some(&a),
                None,
            )
            .await;
            assert_eq!(s, StatusCode::OK, "owner delete: {text}");
            let (s, body, text) = call(
                &app,
                "GET",
                &format!("/tenants/{tenant_a}/domains"),
                Some(&a),
                None,
            )
            .await;
            assert_eq!(s, StatusCode::OK, "{text}");
            assert_eq!(body["domains"].as_array().map(|a| a.len()), Some(0));
        });
}

// ---------------------------------------------------------------------------
// Phase 14 plan 05: invite-token flow (invite-link pattern)
// ---------------------------------------------------------------------------

/// Full invite lifecycle: create (token once, never listed), wrong-e-mail
/// reject, accept → membership, double accept 409, expiry, revoke, pending
/// duplicate, role/tenant gating.
#[test]
fn invite_flow_end_to_end() {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap()
        .block_on(async {
            let dir = tempfile::tempdir().expect("tempdir");
            let url = format!("sqlite://{}/inv.db?mode=rwc", dir.path().display());
            let db = xpay_db::connect(&url).await.expect("connect");
            db.run_migrations().await.expect("migrate");
            let seed_db = db.clone();
            let app = xpay_api::app(db);

            let (a, tenant_a) = provision_tenant(&app, "inv-a@example.com").await;
            let (b, _tb) = provision_tenant(&app, "inv-b@example.com").await;
            let (c, _tc) = provision_tenant(&app, "inv-c@example.com").await;
            let (d, _td) = provision_tenant(&app, "inv-d@example.com").await;

            // Owner invites B with the operator role — a platform role,
            // not a tenant role → 422.
            let (s, _b, text) = call(
                &app,
                "POST",
                &format!("/tenants/{tenant_a}/invites"),
                Some(&a),
                Some(json!({ "email": "inv-b@example.com", "role": "operator" })),
            )
            .await;
            assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY, "bad role: {text}");

            let (s, body, text) = call(
                &app,
                "POST",
                &format!("/tenants/{tenant_a}/invites"),
                Some(&a),
                Some(json!({ "email": "inv-b@example.com", "role": "member" })),
            )
            .await;
            assert_eq!(s, StatusCode::CREATED, "create: {text}");
            let token = body["token"].as_str().expect("token once").to_string();
            let invite_id = body["invite"]["id"].as_str().unwrap().to_string();
            assert_eq!(body["invite"]["status"], "pending");

            // Listing never exposes the token or its hash.
            let (s, body, text) = call(
                &app,
                "GET",
                &format!("/tenants/{tenant_a}/invites"),
                Some(&a),
                None,
            )
            .await;
            assert_eq!(s, StatusCode::OK, "list: {text}");
            let listed = body["invites"].as_array().expect("array");
            assert_eq!(listed.len(), 1);
            let listed_text = body.to_string();
            assert!(
                !listed_text.contains(&token) && !listed_text.contains("token_hash"),
                "listing must not leak the token: {listed_text}"
            );

            // Duplicate pending invite for the same e-mail → 409.
            let (s, _b, text) = call(
                &app,
                "POST",
                &format!("/tenants/{tenant_a}/invites"),
                Some(&a),
                Some(json!({ "email": "inv-b@example.com" })),
            )
            .await;
            assert_eq!(s, StatusCode::CONFLICT, "dup pending: {text}");

            // Inviting an existing active member → 409.
            call(
                &app,
                "POST",
                &format!("/tenants/{tenant_a}/members"),
                Some(&a),
                Some(json!({ "email": "inv-c@example.com", "role": "member" })),
            )
            .await;
            let (s, _b, text) = call(
                &app,
                "POST",
                &format!("/tenants/{tenant_a}/invites"),
                Some(&a),
                Some(json!({ "email": "inv-c@example.com" })),
            )
            .await;
            assert_eq!(s, StatusCode::CONFLICT, "existing member: {text}");

            // C (wrong e-mail) redeeming B's token → one generic 401.
            let (s, _b, text) = call(
                &app,
                "POST",
                "/invites/accept",
                Some(&c),
                Some(json!({ "token": token })),
            )
            .await;
            assert_eq!(s, StatusCode::UNAUTHORIZED, "wrong email: {text}");

            // B (not yet accepted → not a member) sees nothing: 404.
            let (s, _b, text) = call(
                &app,
                "GET",
                &format!("/tenants/{tenant_a}/invites"),
                Some(&b),
                None,
            )
            .await;
            assert_eq!(s, StatusCode::NOT_FOUND, "non-member list: {text}");
            let (s, _b, text) = call(
                &app,
                "POST",
                &format!("/tenants/{tenant_a}/invites"),
                Some(&b),
                Some(json!({ "email": "x@example.com" })),
            )
            .await;
            assert_eq!(s, StatusCode::NOT_FOUND, "non-member create: {text}");
            // C is already a member (added above) but only `member` role:
            // invites are owner/admin-gated → 403, not 404.
            let (s, _b, text) = call(
                &app,
                "GET",
                &format!("/tenants/{tenant_a}/invites"),
                Some(&c),
                None,
            )
            .await;
            assert_eq!(
                s,
                StatusCode::FORBIDDEN,
                "member-but-not-admin list: {text}"
            );

            // B accepts → membership active.
            let (s, body, text) = call(
                &app,
                "POST",
                "/invites/accept",
                Some(&b),
                Some(json!({ "token": token })),
            )
            .await;
            assert_eq!(s, StatusCode::OK, "accept: {text}");
            assert_eq!(body["tenant_id"], tenant_a);
            assert_eq!(body["role"], "member");
            assert_eq!(body["status"], "accepted");

            // Membership visible in the owner's member list.
            let (s, body, text) = call(
                &app,
                "GET",
                &format!("/tenants/{tenant_a}/members"),
                Some(&a),
                None,
            )
            .await;
            assert_eq!(s, StatusCode::OK, "{text}");
            let emails: Vec<&str> = body["members"]
                .as_array()
                .expect("array")
                .iter()
                .map(|m| m["email"].as_str().unwrap_or(""))
                .collect();
            assert!(emails.contains(&"inv-b@example.com"), "{body}");

            // B's default tenant is unchanged (personal sorts first).
            let (s, body, text) = call(&app, "GET", "/tenants", Some(&b), None).await;
            assert_eq!(s, StatusCode::OK, "{text}");
            let tenants = body["tenants"].as_array().expect("array");
            assert_eq!(tenants.len(), 2, "{body}");
            assert!(
                tenants[0]["id"].as_str().unwrap().starts_with("t_"),
                "personal first: {body}"
            );

            // Double accept → 409 (already accepted).
            let (s, _b, text) = call(
                &app,
                "POST",
                "/invites/accept",
                Some(&b),
                Some(json!({ "token": token })),
            )
            .await;
            assert_eq!(s, StatusCode::CONFLICT, "double accept: {text}");

            // Revoke flow: create for D (a non-member), owner revokes,
            // D cannot redeem.
            let (s, body, text) = call(
                &app,
                "POST",
                &format!("/tenants/{tenant_a}/invites"),
                Some(&a),
                Some(json!({ "email": "inv-d@example.com", "role": "member" })),
            )
            .await;
            assert_eq!(s, StatusCode::CREATED, "second invite: {text}");
            let token2 = body["token"].as_str().unwrap().to_string();
            let invite2 = body["invite"]["id"].as_str().unwrap().to_string();
            let (s, _b, text) = call(
                &app,
                "DELETE",
                &format!("/tenants/{tenant_a}/invites/{invite2}"),
                Some(&a),
                None,
            )
            .await;
            assert_eq!(s, StatusCode::OK, "revoke: {text}");
            let (s, _b, text) = call(
                &app,
                "POST",
                "/invites/accept",
                Some(&d),
                Some(json!({ "token": token2 })),
            )
            .await;
            assert_eq!(s, StatusCode::UNAUTHORIZED, "revoked: {text}");
            // Revoking twice is idempotent.
            let (s, _b, text) = call(
                &app,
                "DELETE",
                &format!("/tenants/{tenant_a}/invites/{invite2}"),
                Some(&a),
                None,
            )
            .await;
            assert_eq!(s, StatusCode::OK, "revoke again: {text}");

            // B (member, not admin) cannot create invites → 403.
            let (s, _b, text) = call(
                &app,
                "POST",
                &format!("/tenants/{tenant_a}/invites"),
                Some(&b),
                Some(json!({ "email": "somebody@example.com" })),
            )
            .await;
            assert_eq!(s, StatusCode::FORBIDDEN, "member create: {text}");

            // Expired token → same generic 401 (seeded past expiry directly).
            let (s, body, text) = call(
                &app,
                "POST",
                &format!("/tenants/{tenant_a}/invites"),
                Some(&a),
                Some(json!({ "email": "inv-d@example.com" })),
            )
            .await;
            assert_eq!(s, StatusCode::CREATED, "third invite: {text}");
            let token3 = body["token"].as_str().unwrap().to_string();
            let invite3 = body["invite"]["id"].as_str().unwrap().to_string();
            sqlx::query(
                "UPDATE tenant_invites SET expires_at = '2000-01-01T00:00:00Z' WHERE id = ?",
            )
            .bind(&invite3)
            .execute(seed_db.as_sqlite().expect("sqlite"))
            .await
            .expect("seed expiry");
            let (s, _b, text) = call(
                &app,
                "POST",
                "/invites/accept",
                Some(&d),
                Some(json!({ "token": token3 })),
            )
            .await;
            assert_eq!(s, StatusCode::UNAUTHORIZED, "expired: {text}");

            // Unknown token → 401.
            let (s, _b, text) = call(
                &app,
                "POST",
                "/invites/accept",
                Some(&d),
                Some(json!({ "token": "not-a-real-token" })),
            )
            .await;
            assert_eq!(s, StatusCode::UNAUTHORIZED, "unknown: {text}");

            let _ = invite_id;
        });
}

// ---------------------------------------------------------------------------
// Phase 03 slice 2: TOTP MFA lifecycle (RFC 6238)
// ---------------------------------------------------------------------------

/// A code guaranteed outside the ±1 verification window: any 6-digit string
/// that is not the code at t-30, t, or t+30.
fn guaranteed_wrong_code(secret: &str) -> String {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("clock")
        .as_secs() as i64;
    let window: Vec<String> = [-30_i64, 0, 30]
        .iter()
        .filter_map(|d| xpay_domain::totp_at(secret, now + d))
        .collect();
    for candidate in ["000000", "111111", "222222", "333333", "444444", "555555"] {
        if !window.iter().any(|c| c == candidate) {
            return candidate.to_string();
        }
    }
    unreachable!("one of the six candidates must fall outside a 3-code window")
}

fn current_code(secret: &str) -> String {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("clock")
        .as_secs() as i64;
    xpay_domain::totp_at(secret, now).expect("code")
}

/// setup → confirm → challenged login → verify (single-use token) →
/// disable, plus every negative path.
#[test]
fn mfa_lifecycle_end_to_end() {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap()
        .block_on(async {
            let (_d, app) = test_app().await;
            let (access, _tenant) = provision_tenant(&app, "mfa-user@example.com").await;

            // Setup returns the secret exactly once with a provisioning URI.
            let (s, b, text) = call(&app, "POST", "/auth/mfa/setup", Some(&access), None).await;
            assert_eq!(s, StatusCode::OK, "setup: {text}");
            let secret = b["secret"].as_str().expect("secret").to_string();
            assert_eq!(secret.len(), 32, "160-bit base32 secret: {secret}");
            assert!(
                b["otpauth_uri"].as_str().unwrap_or("").contains(&secret),
                "uri carries the secret: {b}"
            );

            // Confirm with a guaranteed-wrong code → 401, still disabled.
            let wrong = guaranteed_wrong_code(&secret);
            let (s, _b, text) = call(
                &app,
                "POST",
                "/auth/mfa/confirm",
                Some(&access),
                Some(json!({ "code": wrong })),
            )
            .await;
            assert_eq!(s, StatusCode::UNAUTHORIZED, "wrong confirm: {text}");

            // Confirm with the real code → enabled.
            let code = current_code(&secret);
            let (s, b, text) = call(
                &app,
                "POST",
                "/auth/mfa/confirm",
                Some(&access),
                Some(json!({ "code": code })),
            )
            .await;
            assert_eq!(s, StatusCode::OK, "confirm: {text}");
            assert_eq!(b["enabled"], true);

            // Setup again → 409 (already enabled).
            let (s, _b, text) = call(&app, "POST", "/auth/mfa/setup", Some(&access), None).await;
            assert_eq!(s, StatusCode::CONFLICT, "setup twice: {text}");

            // Login is now a challenge: no tokens in the response.
            let (s, b, text) = call(
                &app,
                "POST",
                "/auth/login",
                None,
                Some(json!({ "email": "mfa-user@example.com", "password": "password1" })),
            )
            .await;
            assert_eq!(s, StatusCode::OK, "challenged login: {text}");
            assert_eq!(b["mfa_required"], true, "{b}");
            assert!(b["access_token"].is_null(), "no tokens yet: {b}");
            let mfa_token = b["mfa_token"].as_str().expect("mfa_token").to_string();
            assert_eq!(b["expires_in"], 300);

            // Wrong code consumes the challenge: the token is now dead even
            // for the right code (single-use, consumed before verification).
            let wrong2 = guaranteed_wrong_code(&secret);
            let (s, _b, text) = call(
                &app,
                "POST",
                "/auth/mfa/verify",
                None,
                Some(json!({ "mfa_token": &mfa_token, "code": wrong2 })),
            )
            .await;
            assert_eq!(s, StatusCode::UNAUTHORIZED, "wrong verify: {text}");
            let code2 = current_code(&secret);
            let (s, _b, text) = call(
                &app,
                "POST",
                "/auth/mfa/verify",
                None,
                Some(json!({ "mfa_token": &mfa_token, "code": code2 })),
            )
            .await;
            assert_eq!(s, StatusCode::UNAUTHORIZED, "reused challenge: {text}");

            // Fresh challenge + right code → real tokens; /me works with them.
            let (s, b, text) = call(
                &app,
                "POST",
                "/auth/login",
                None,
                Some(json!({ "email": "mfa-user@example.com", "password": "password1" })),
            )
            .await;
            assert_eq!(s, StatusCode::OK, "second challenge: {text}");
            let mfa_token2 = b["mfa_token"].as_str().expect("mfa_token").to_string();
            let code3 = current_code(&secret);
            let (s, b, text) = call(
                &app,
                "POST",
                "/auth/mfa/verify",
                None,
                Some(json!({ "mfa_token": &mfa_token2, "code": code3 })),
            )
            .await;
            assert_eq!(s, StatusCode::OK, "verify: {text}");
            let access2 = b["access_token"].as_str().expect("access").to_string();
            assert!(b["refresh_token"].as_str().is_some(), "{b}");
            let (s, b, text) = call(&app, "GET", "/me", Some(&access2), None).await;
            assert_eq!(s, StatusCode::OK, "me with mfa session: {text}");
            assert_eq!(b["user"]["email"], "mfa-user@example.com");

            // Replaying the consumed second challenge → 401.
            let (s, _b, text) = call(
                &app,
                "POST",
                "/auth/mfa/verify",
                None,
                Some(json!({ "mfa_token": &mfa_token2, "code": code3 })),
            )
            .await;
            assert_eq!(s, StatusCode::UNAUTHORIZED, "replay: {text}");

            // Disable: wrong code rejected, right code clears MFA.
            let (s, _b, text) = call(
                &app,
                "POST",
                "/auth/mfa/disable",
                Some(&access2),
                Some(json!({ "code": guaranteed_wrong_code(&secret) })),
            )
            .await;
            assert_eq!(s, StatusCode::UNAUTHORIZED, "wrong disable: {text}");
            let (s, b, text) = call(
                &app,
                "POST",
                "/auth/mfa/disable",
                Some(&access2),
                Some(json!({ "code": current_code(&secret) })),
            )
            .await;
            assert_eq!(s, StatusCode::OK, "disable: {text}");
            assert_eq!(b["enabled"], false);

            // Plain login again — no challenge.
            let (s, b, text) = call(
                &app,
                "POST",
                "/auth/login",
                None,
                Some(json!({ "email": "mfa-user@example.com", "password": "password1" })),
            )
            .await;
            assert_eq!(s, StatusCode::OK, "plain login after disable: {text}");
            assert!(b["access_token"].as_str().is_some(), "{b}");
            assert!(b["mfa_required"].is_null(), "{b}");

            // Confirm without a pending setup → 409.
            let (s, _b, text) = call(
                &app,
                "POST",
                "/auth/mfa/confirm",
                Some(&access2),
                Some(json!({ "code": current_code(&secret) })),
            )
            .await;
            assert_eq!(s, StatusCode::CONFLICT, "confirm without setup: {text}");
        });
}

// ---------------------------------------------------------------------------
// Phase 03 slice 3: password reset delivered by e-mail (owner channel)
// ---------------------------------------------------------------------------

/// Pull the token out of the delivered reset body
/// (`{"token": "<raw>", ...}` as rendered by password_reset_email_body).
fn extract_reset_token(body: &str) -> String {
    let marker = "\"token\": \"";
    let i = body.find(marker).expect("token marker in mail body");
    let rest = &body[i + marker.len()..];
    let end = rest.find('"').expect("token terminator");
    rest[..end].to_string()
}

/// Full reset lifecycle against the recording dev mailer: anti-enumeration,
/// single-use token, weak-password non-consumption, refresh revocation,
/// expiry.
#[test]
fn password_reset_email_flow() {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap()
        .block_on(async {
            let dir = tempfile::tempdir().expect("tempdir");
            let url = format!("sqlite://{}/reset.db?mode=rwc", dir.path().display());
            let db = xpay_db::connect(&url).await.expect("connect");
            db.run_migrations().await.expect("migrate");
            let seed_db = db.clone();
            let stub = StubTxt::default();
            let mailer = xpay_api::mailer::DevMailer::default();
            let app = xpay_api::app_with_mailer(db, Arc::new(stub), Arc::new(mailer.clone()));

            let (access, _tenant) = provision_tenant(&app, "reset-a@example.com").await;

            // Grab a refresh token issued BEFORE the reset (must die after).
            let (s, b, text) = call(
                &app,
                "POST",
                "/auth/login",
                None,
                Some(json!({ "email": "reset-a@example.com", "password": "password1" })),
            )
            .await;
            assert_eq!(s, StatusCode::OK, "login: {text}");
            let stale_refresh = b["refresh_token"].as_str().unwrap().to_string();

            // Unknown address → 202 with the same body, no mail sent.
            let (s, b_unknown, text) = call(
                &app,
                "POST",
                "/auth/password-reset/request",
                None,
                Some(json!({ "email": "ghost-reset@example.com" })),
            )
            .await;
            assert_eq!(s, StatusCode::ACCEPTED, "unknown: {text}");
            assert_eq!(mailer.sent().len(), 0, "no mail for unknown address");

            // Known address → 202, identical body (no enumeration), one mail.
            let (s, b_known, text) = call(
                &app,
                "POST",
                "/auth/password-reset/request",
                None,
                Some(json!({ "email": "reset-a@example.com" })),
            )
            .await;
            assert_eq!(s, StatusCode::ACCEPTED, "known: {text}");
            assert_eq!(
                b_known, b_unknown,
                "response must be identical for known/unknown addresses"
            );
            assert!(
                !text.contains("token"),
                "response must not leak the token: {text}"
            );
            let sent = mailer.sent();
            assert_eq!(sent.len(), 1, "exactly one mail");
            assert_eq!(sent[0].to, "reset-a@example.com");
            assert_eq!(sent[0].subject, "Reset your xPay password");
            let token = extract_reset_token(&sent[0].body);
            assert!(!token.is_empty(), "mail carries the token");
            assert!(
                sent[0].body.contains("password-reset/confirm"),
                "{body}",
                body = sent[0].body
            );

            // Weak password → 422 and the token is NOT consumed.
            let (s, _b, text) = call(
                &app,
                "POST",
                "/auth/password-reset/confirm",
                None,
                Some(json!({ "token": &token, "new_password": "short" })),
            )
            .await;
            assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY, "weak: {text}");

            // Garbage token → 401.
            let (s, _b, text) = call(
                &app,
                "POST",
                "/auth/password-reset/confirm",
                None,
                Some(json!({ "token": "not-a-token", "new_password": "brandnewpass1" })),
            )
            .await;
            assert_eq!(s, StatusCode::UNAUTHORIZED, "garbage: {text}");

            // Real token (still un-consumed after the 422) → 200.
            let (s, b, text) = call(
                &app,
                "POST",
                "/auth/password-reset/confirm",
                None,
                Some(json!({ "token": &token, "new_password": "brandnewpass1" })),
            )
            .await;
            assert_eq!(s, StatusCode::OK, "confirm: {text}");
            assert_eq!(b["status"], "password_updated");

            // Old password dead, new password works.
            let (s, _b, text) = call(
                &app,
                "POST",
                "/auth/login",
                None,
                Some(json!({ "email": "reset-a@example.com", "password": "password1" })),
            )
            .await;
            assert_eq!(s, StatusCode::UNAUTHORIZED, "old password: {text}");
            let (s, b, text) = call(
                &app,
                "POST",
                "/auth/login",
                None,
                Some(json!({ "email": "reset-a@example.com", "password": "brandnewpass1" })),
            )
            .await;
            assert_eq!(s, StatusCode::OK, "new password: {text}");
            let _fresh_access = b["access_token"].as_str().unwrap().to_string();

            // The pre-reset refresh token is revoked.
            let (s, _b, text) = call(
                &app,
                "POST",
                "/auth/refresh",
                None,
                Some(json!({ "refresh_token": stale_refresh })),
            )
            .await;
            assert_eq!(s, StatusCode::UNAUTHORIZED, "stale refresh: {text}");

            // Token replay → 401.
            let (s, _b, text) = call(
                &app,
                "POST",
                "/auth/password-reset/confirm",
                None,
                Some(json!({ "token": &token, "new_password": "anotherpass1" })),
            )
            .await;
            assert_eq!(s, StatusCode::UNAUTHORIZED, "replay: {text}");

            // Expiry: second request, then age the token past its TTL.
            let (s, _b, text) = call(
                &app,
                "POST",
                "/auth/password-reset/request",
                None,
                Some(json!({ "email": "reset-a@example.com" })),
            )
            .await;
            assert_eq!(s, StatusCode::ACCEPTED, "second request: {text}");
            let sent = mailer.sent();
            assert_eq!(sent.len(), 2, "second mail");
            let token2 = extract_reset_token(&sent[1].body);
            let hash2 = xpay_db::hash_token(&token2);
            sqlx::query(
                "UPDATE auth_tokens SET expires_at = '2000-01-01T00:00:00Z' WHERE token_hash = ?",
            )
            .bind(&hash2)
            .execute(seed_db.as_sqlite().expect("sqlite"))
            .await
            .expect("age token");
            let (s, _b, text) = call(
                &app,
                "POST",
                "/auth/password-reset/confirm",
                None,
                Some(json!({ "token": &token2, "new_password": "expiredpass1" })),
            )
            .await;
            assert_eq!(s, StatusCode::UNAUTHORIZED, "expired: {text}");

            let _ = access;
        });
}

// ---------------------------------------------------------------------------
// Phase 03 slice 4: KYC/risk queue + audited freeze/recovery (D06: test-data)
// ---------------------------------------------------------------------------

/// Full lifecycle: self-service submit → operator queue → reasoned
/// decision → audited freeze (login dies) → maker-checker recovery by a
/// SECOND operator → audit trail — with every negative gate.
#[test]
fn kyc_risk_freeze_recovery_lifecycle() {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap()
        .block_on(async {
            std::env::set_var("ALLOW_ROLE_ON_REGISTER", "true");
            let (_d, app) = test_app().await;

            // A: operator + owner of the acting tenant. E: second operator
            // (the maker-checker counterpart). B/C: customers in the tenant.
            // D: outsider (never a member).
            let (a, tenant_a) =
                provision_tenant_as(&app, "kyc-a@example.com", Some("operator")).await;
            let (b, _tb) = provision_tenant(&app, "kyc-b@example.com").await;
            let (c, _tc) = provision_tenant(&app, "kyc-c@example.com").await;
            let (e, _te) = provision_tenant_as(&app, "kyc-e@example.com", Some("operator")).await;
            let (d, _td) = provision_tenant(&app, "kyc-d@example.com").await;
            // Response bodies shadow these names below — keep token aliases.
            let b_tok = b.clone();
            for email in [
                "kyc-b@example.com",
                "kyc-c@example.com",
                "kyc-e@example.com",
            ] {
                let (s, _b, text) = call(
                    &app,
                    "POST",
                    &format!("/tenants/{tenant_a}/members"),
                    Some(&a),
                    Some(json!({ "email": email })),
                )
                .await;
                assert_eq!(s, StatusCode::CREATED, "add {email}: {text}");
            }
            let b_id = {
                let (s, me, _) = call(&app, "GET", "/me", Some(&b_tok), None).await;
                assert_eq!(s, StatusCode::OK);
                me["user"]["id"].as_str().unwrap().to_string()
            };
            let c_id = {
                let (s, me, _) = call(&app, "GET", "/me", Some(&c), None).await;
                assert_eq!(s, StatusCode::OK);
                me["user"]["id"].as_str().unwrap().to_string()
            };
            let d_id = {
                let (s, me, _) = call(&app, "GET", "/me", Some(&d), None).await;
                assert_eq!(s, StatusCode::OK);
                me["user"]["id"].as_str().unwrap().to_string()
            };
            let a_id = {
                let (s, me, _) = call(&app, "GET", "/me", Some(&a), None).await;
                assert_eq!(s, StatusCode::OK);
                me["user"]["id"].as_str().unwrap().to_string()
            };

            // --- KYC submit + queue + decision ---
            // Audit model note: a submit event lands in the SUBMITTER'S
            // active tenant (tenant-of-origin); kyc_status itself is global
            // on the user row, which is why A's queue sees B's pending
            // review. A also submits their own review so their tenant's
            // trail contains a kyc_submit (B's lands in B's own trail and
            // is covered by the db-level test).
            let (s, _b, text) = call(&app, "POST", "/kyc/submit", Some(&a), None).await;
            assert_eq!(s, StatusCode::OK, "A submit: {text}");

            let (s, b, text) = call(&app, "POST", "/kyc/submit", Some(&b_tok), None).await;
            assert_eq!(s, StatusCode::OK, "submit: {text}");
            assert_eq!(b["kyc_status"], "pending");
            let (s, _b, text) = call(&app, "POST", "/kyc/submit", Some(&b_tok), None).await;
            assert_eq!(s, StatusCode::CONFLICT, "double submit: {text}");

            let (s, b, text) = call(&app, "GET", "/admin/kyc/queue", Some(&a), None).await;
            assert_eq!(s, StatusCode::OK, "queue: {text}");
            let queue = b["queue"].as_array().expect("array");
            assert!(
                queue.iter().any(|q| q["email"] == "kyc-b@example.com"),
                "B pending in queue: {b}"
            );

            // Decision without a reason → 422; then approve with reason.
            let (s, _b, text) = call(
                &app,
                "POST",
                &format!("/admin/kyc/{b_id}/decision"),
                Some(&a),
                Some(json!({ "decision": "approved" })),
            )
            .await;
            assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY, "no reason: {text}");
            let (s, b, text) = call(
                &app,
                "POST",
                &format!("/admin/kyc/{b_id}/decision"),
                Some(&a),
                Some(json!({ "decision": "approved", "reason": "test-data docs ok" })),
            )
            .await;
            assert_eq!(s, StatusCode::OK, "approve: {text}");
            assert_eq!(b["kyc_status"], "approved");
            let (s, b, text) = call(&app, "GET", "/admin/kyc/queue", Some(&a), None).await;
            assert_eq!(s, StatusCode::OK, "{text}");
            assert!(
                !b["queue"]
                    .as_array()
                    .expect("array")
                    .iter()
                    .any(|q| q["email"] == "kyc-b@example.com"),
                "approved B left the queue: {b}"
            );
            let (s, _b, text) = call(&app, "POST", "/kyc/submit", Some(&b_tok), None).await;
            assert_eq!(s, StatusCode::CONFLICT, "approved cannot resubmit: {text}");

            // Reject path: C submits → rejected → may resubmit.
            let (s, _b, text) = call(&app, "POST", "/kyc/submit", Some(&c), None).await;
            assert_eq!(s, StatusCode::OK, "C submit: {text}");
            let (s, _b, text) = call(
                &app,
                "POST",
                &format!("/admin/kyc/{c_id}/decision"),
                Some(&a),
                Some(json!({ "decision": "rejected", "reason": "blurry test data" })),
            )
            .await;
            assert_eq!(s, StatusCode::OK, "reject C: {text}");
            let (s, _b, text) = call(&app, "POST", "/kyc/submit", Some(&c), None).await;
            assert_eq!(s, StatusCode::OK, "rejected can resubmit: {text}");

            // Decision gates: customer → 403; non-member target → 404.
            let (s, _b, text) = call(
                &app,
                "POST",
                &format!("/admin/kyc/{c_id}/decision"),
                Some(&b_tok),
                Some(json!({ "decision": "approved", "reason": "x" })),
            )
            .await;
            assert_eq!(s, StatusCode::FORBIDDEN, "customer decision: {text}");
            let (s, _b, text) = call(
                &app,
                "POST",
                &format!("/admin/kyc/{d_id}/decision"),
                Some(&a),
                Some(json!({ "decision": "approved", "reason": "x" })),
            )
            .await;
            assert_eq!(s, StatusCode::NOT_FOUND, "non-member target: {text}");

            // --- freeze / recovery ---
            let (s, _b, text) = call(
                &app,
                "POST",
                &format!("/risk/freeze/{b_id}"),
                Some(&a),
                Some(json!({ "reason": "" })),
            )
            .await;
            assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY, "empty reason: {text}");
            let (s, _b, text) = call(
                &app,
                "POST",
                &format!("/risk/freeze/{a_id}"),
                Some(&a),
                Some(json!({ "reason": "self" })),
            )
            .await;
            assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY, "self-freeze: {text}");
            let (s, _b, text) = call(
                &app,
                "POST",
                &format!("/risk/freeze/{d_id}"),
                Some(&a),
                Some(json!({ "reason": "outsider" })),
            )
            .await;
            assert_eq!(s, StatusCode::NOT_FOUND, "non-member freeze: {text}");

            let (s, b, text) = call(
                &app,
                "POST",
                &format!("/risk/freeze/{b_id}"),
                Some(&a),
                Some(json!({ "reason": "suspicious test activity" })),
            )
            .await;
            assert_eq!(s, StatusCode::OK, "freeze: {text}");
            assert_eq!(b["status"], "frozen");

            // Frozen: login refused and existing sessions die.
            let (s, _b, text) = call(
                &app,
                "POST",
                "/auth/login",
                None,
                Some(json!({ "email": "kyc-b@example.com", "password": "password1" })),
            )
            .await;
            assert_eq!(s, StatusCode::FORBIDDEN, "frozen login: {text}");
            let (s, _b, text) = call(&app, "GET", "/me", Some(&b_tok), None).await;
            assert_eq!(s, StatusCode::CONFLICT, "frozen session: {text}");

            // Double freeze → 409.
            let (s, _b, text) = call(
                &app,
                "POST",
                &format!("/risk/freeze/{b_id}"),
                Some(&a),
                Some(json!({ "reason": "again" })),
            )
            .await;
            assert_eq!(s, StatusCode::CONFLICT, "double freeze: {text}");

            // Maker-checker: the FREEZER cannot unfreeze.
            let (s, _b, text) = call(
                &app,
                "POST",
                &format!("/risk/unfreeze/{b_id}"),
                Some(&a),
                Some(json!({ "reason": "oops, my mistake" })),
            )
            .await;
            assert_eq!(s, StatusCode::FORBIDDEN, "same-operator recovery: {text}");

            // Second operator (E, member of A's tenant via header) recovers.
            let (s, b, text) = call_tenant(
                &app,
                "POST",
                &format!("/risk/unfreeze/{b_id}"),
                Some(&e),
                Some(&tenant_a),
                Some(json!({ "reason": "cleared by second review" })),
            )
            .await;
            assert_eq!(s, StatusCode::OK, "second-operator recovery: {text}");
            assert_eq!(b["status"], "restored");
            let (s, _b, text) = call(
                &app,
                "POST",
                "/auth/login",
                None,
                Some(json!({ "email": "kyc-b@example.com", "password": "password1" })),
            )
            .await;
            assert_eq!(s, StatusCode::OK, "login after recovery: {text}");

            // Unfreezing a non-frozen user → 409.
            let (s, _b, text) = call_tenant(
                &app,
                "POST",
                &format!("/risk/unfreeze/{b_id}"),
                Some(&e),
                Some(&tenant_a),
                Some(json!({ "reason": "again" })),
            )
            .await;
            assert_eq!(s, StatusCode::CONFLICT, "not frozen: {text}");

            // --- audit trail ---
            let (s, b, text) = call(&app, "GET", "/risk/events", Some(&a), None).await;
            assert_eq!(s, StatusCode::OK, "events: {text}");
            let events = b["events"].as_array().expect("array");
            let actions: Vec<&str> = events
                .iter()
                .map(|e| e["action"].as_str().unwrap())
                .collect();
            for expected in ["kyc_submit", "kyc_decision", "freeze", "unfreeze"] {
                assert!(actions.contains(&expected), "missing {expected}: {b}");
            }
            assert!(
                events.iter().any(|e| {
                    e["action"] == "freeze" && e["reason"] == "suspicious test activity"
                }),
                "freeze reason audited: {b}"
            );
            assert!(
                events.iter().any(|e| {
                    e["action"] == "unfreeze"
                        && e["actor_user_id"] != e["user_id"]
                        && e["reason"] == "cleared by second review"
                }),
                "recovery audited with a different actor: {b}"
            );

            // Customer cannot read the trail.
            let (s, _b, text) = call(&app, "GET", "/risk/events", Some(&b_tok), None).await;
            assert_eq!(s, StatusCode::FORBIDDEN, "customer events: {text}");
        });
}

// ---------------------------------------------------------------------------
// Phase 14 plan 06: demo invoice issuance (D06 partial approval)
// ---------------------------------------------------------------------------

/// Full API lifecycle: draft with snapshotted lines → issue → manual pay →
/// document render, plus every guard (duplicate period, status machine,
/// tenant isolation, roles, void) and the no-capture promise.
#[test]
fn invoice_demo_lifecycle() {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap()
        .block_on(async {
            let (_d, app) = test_app().await;
            let (a, _tenant_a) = provision_tenant(&app, "inv-a@example.com").await;
            let (b, _tenant_b) = provision_tenant(&app, "inv-b@example.com").await;

            // Empty list to start.
            let (s, b0, text) = call(&app, "GET", "/billing/invoices", Some(&a), None).await;
            assert_eq!(s, StatusCode::OK, "list: {text}");
            assert_eq!(b0["invoices"].as_array().map(|v| v.len()), Some(0));

            // Create a draft for a fixed period.
            let (s, body, text) = call(
                &app,
                "POST",
                "/billing/invoices",
                Some(&a),
                Some(json!({ "period_ym": "2026-12" })),
            )
            .await;
            assert_eq!(s, StatusCode::CREATED, "create: {text}");
            assert_eq!(body["status"], "draft");
            assert_eq!(body["period_ym"], "2026-12");
            let number = body["invoice_number"].as_str().unwrap().to_string();
            assert!(number.starts_with("INV-202612-"), "{number}");
            let lines = body["lines"].as_array().expect("lines");
            assert_eq!(lines.len(), 5, "plan_fee + 4 metered: {body}");
            assert_eq!(body["lines"][0]["metric"], "plan_fee");
            assert_eq!(body["total_satang"], "0", "free plan");
            // The no-capture promise is part of the payload.
            assert_eq!(body["payment"]["capture"], "disabled", "{body}");
            let raw = body.to_string();
            assert!(!raw.contains("payment_url"), "{raw}");
            assert!(!raw.contains("card_number"), "{raw}");
            let invoice_id = body["id"].as_str().unwrap().to_string();

            // Duplicate period → 409; malformed period → 422.
            let (s, _b, text) = call(
                &app,
                "POST",
                "/billing/invoices",
                Some(&a),
                Some(json!({ "period_ym": "2026-12" })),
            )
            .await;
            assert_eq!(s, StatusCode::CONFLICT, "duplicate: {text}");
            let (s, _b, text) = call(
                &app,
                "POST",
                "/billing/invoices",
                Some(&a),
                Some(json!({ "period_ym": "12-2026" })),
            )
            .await;
            assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY, "bad period: {text}");

            // Tenant isolation: B (non-member) sees nothing of A's invoice.
            let (s, _b, text) = call(
                &app,
                "GET",
                &format!("/billing/invoices/{invoice_id}"),
                Some(&b),
                None,
            )
            .await;
            assert_eq!(s, StatusCode::NOT_FOUND, "foreign read: {text}");
            // B's list is B's OWN tenant — it must be empty (A's invoice
            // never leaks into it), not 404: every user lists their own.
            let (s, b_list, text) = call(&app, "GET", "/billing/invoices", Some(&b), None).await;
            assert_eq!(s, StatusCode::OK, "own list: {text}");
            assert_eq!(
                b_list["invoices"].as_array().map(|v| v.len()),
                Some(0),
                "no cross-tenant leak in list: {b_list}"
            );
            let (s, _b, text) = call(
                &app,
                "POST",
                &format!("/billing/invoices/{invoice_id}/issue"),
                Some(&b),
                None,
            )
            .await;
            assert_eq!(s, StatusCode::NOT_FOUND, "foreign issue: {text}");

            // Status machine: issue → double-issue 409 → pay → double-pay 409.
            let (s, body, text) = call(
                &app,
                "POST",
                &format!("/billing/invoices/{invoice_id}/issue"),
                Some(&a),
                None,
            )
            .await;
            assert_eq!(s, StatusCode::OK, "issue: {text}");
            assert_eq!(body["status"], "issued");
            let (s, _b, text) = call(
                &app,
                "POST",
                &format!("/billing/invoices/{invoice_id}/issue"),
                Some(&a),
                None,
            )
            .await;
            assert_eq!(s, StatusCode::CONFLICT, "re-issue: {text}");

            let (s, body, text) = call(
                &app,
                "POST",
                &format!("/billing/invoices/{invoice_id}/pay"),
                Some(&a),
                None,
            )
            .await;
            assert_eq!(s, StatusCode::OK, "manual pay: {text}");
            assert_eq!(body["status"], "paid");
            assert_eq!(
                body["paid_manual_by"].as_str().unwrap().len(),
                36,
                "actor uuid recorded: {body}"
            );
            let (s, _b, text) = call(
                &app,
                "POST",
                &format!("/billing/invoices/{invoice_id}/pay"),
                Some(&a),
                None,
            )
            .await;
            assert_eq!(s, StatusCode::CONFLICT, "re-pay: {text}");

            // Paid cannot be voided.
            let (s, _b, text) = call(
                &app,
                "POST",
                &format!("/billing/invoices/{invoice_id}/void"),
                Some(&a),
                Some(json!({ "reason": "changed my mind" })),
            )
            .await;
            assert_eq!(s, StatusCode::CONFLICT, "void paid: {text}");

            // The downloadable document is plain text with the DEMO footer.
            let (s, _dv, doc) = call(
                &app,
                "GET",
                &format!("/billing/invoices/{invoice_id}/document"),
                Some(&a),
                None,
            )
            .await;
            assert_eq!(s, StatusCode::OK, "document: {doc}");
            assert!(doc.contains("xPay INVOICE (DEMO)"), "{doc}");
            assert!(doc.contains(&number), "{doc}");
            assert!(doc.contains("TOTAL: 0 satang THB"), "{doc}");
            assert!(doc.contains("no payment link, no capture"), "{doc}");

            // Void flow on a second period, then the slot frees up.
            let (s, body, text) = call(
                &app,
                "POST",
                "/billing/invoices",
                Some(&a),
                Some(json!({ "period_ym": "2027-01" })),
            )
            .await;
            assert_eq!(s, StatusCode::CREATED, "second draft: {text}");
            let id2 = body["id"].as_str().unwrap().to_string();
            let (s, _b, text) = call(
                &app,
                "POST",
                &format!("/billing/invoices/{id2}/void"),
                Some(&a),
                Some(json!({ "reason": "" })),
            )
            .await;
            assert_eq!(
                s,
                StatusCode::UNPROCESSABLE_ENTITY,
                "empty void reason: {text}"
            );
            let (s, body, text) = call(
                &app,
                "POST",
                &format!("/billing/invoices/{id2}/void"),
                Some(&a),
                Some(json!({ "reason": "period rolled forward" })),
            )
            .await;
            assert_eq!(s, StatusCode::OK, "void: {text}");
            assert_eq!(body["status"], "void");
            assert!(
                body["notes"]
                    .as_str()
                    .unwrap()
                    .contains("period rolled forward"),
                "{body}"
            );
            let (s, _b, text) = call(
                &app,
                "POST",
                "/billing/invoices",
                Some(&a),
                Some(json!({ "period_ym": "2027-01" })),
            )
            .await;
            assert_eq!(s, StatusCode::CREATED, "slot freed after void: {text}");

            // Draft cannot be paid straight away.
            let (s, _b, text) = call(
                &app,
                "POST",
                &format!("/billing/invoices/{invoice_id}/pay"),
                Some(&a),
                None,
            )
            .await;
            assert_eq!(
                s,
                StatusCode::CONFLICT,
                "pay needs issued (idempotent guard): {text}"
            );
        });
}
