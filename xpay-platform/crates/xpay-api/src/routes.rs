//! REST (openapi.yaml), GraphQL (schema.graphql) and SSE surfaces.
//!
//! Resource ownership: every deposit/withdrawal/wallet/ledger/SSE path is
//! scoped to the authenticated caller (or a role with an explicit grant).

use axum::{
    extract::{Path, Query, State},
    http::{HeaderMap, StatusCode},
    response::{
        sse::{Event, Sse},
        IntoResponse, Response,
    },
    routing::{get, post},
    Json, Router,
};
use serde::Deserialize;
use serde_json::json;
use std::convert::Infallible;
use std::time::Duration;
use xpay_db::{ClaimedEvent, DbError};
use xpay_domain::{Permission, Role};

use crate::auth::{authenticate, error_response, require_permission, AppState};

/// Build financial/contract routes around an existing auth router state.
pub fn financial_routes() -> Router<AppState> {
    Router::new()
        // openapi.yaml deposits
        .route("/deposits", post(create_deposit))
        .route("/deposits/{deposit_id}", get(get_deposit))
        .route("/deposits/{deposit_id}/slip", post(upload_slip))
        .route("/deposits/{deposit_id}/cancel", post(cancel_deposit))
        // openapi.yaml withdrawals
        .route("/withdrawals", post(create_withdrawal))
        .route("/withdrawals/{withdrawal_id}", get(get_withdrawal))
        // wallet balance ops (integer atomic units)
        .route("/wallets/{id}/reserve", post(reserve))
        .route("/wallets/{id}/release", post(release))
        // settlement is internal; exposed for tests/demo under auth as finance
        .route("/settlements", post(post_settlement_route))
        // GraphQL authorized queries
        .route("/graphql", post(graphql))
        // SSE stream
        .route("/events/stream", get(sse_stream))
}

// ---------------------------------------------------------------------------
// helpers
// ---------------------------------------------------------------------------

fn amount_str(v: i64) -> String {
    v.to_string()
}

fn parse_amount(s: &str) -> Result<i64, DbError> {
    // D02 pending: accept integer atomic units as the decimal-string form.
    s.trim().parse::<i64>().map_err(|_| {
        xpay_domain::DomainError::InvalidConfig {
            field: "amount",
            reason: format!("expected integer atomic units, got {s:?}"),
        }
        .into()
    })
}

fn deposit_json(d: &xpay_domain::Deposit) -> serde_json::Value {
    json!({
        "id": d.id,
        "status": d.status,
        "reference": d.reference,
        "amount": amount_str(d.amount),
        "currency": d.currency,
        "provider_id": d.provider_id,
        "subtransaction_id": d.subtransaction_id,
        "settlement_id": d.settlement_id,
        "ledger_id": d.ledger_id,
    })
}

fn withdrawal_json(w: &xpay_domain::Withdrawal) -> serde_json::Value {
    json!({
        "id": w.id,
        "status": w.status,
        "amount": amount_str(w.amount),
        "currency": w.currency,
        "provider_id": w.provider_id,
        "subtransaction_id": w.subtransaction_id,
        "settlement_id": w.settlement_id,
        "ledger_id": w.ledger_id,
    })
}

// ---------------------------------------------------------------------------
// deposits
// ---------------------------------------------------------------------------

#[derive(Deserialize)]
struct DepositCreate {
    reference: String,
    amount: String,
    currency: String,
}

async fn create_deposit(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<DepositCreate>,
) -> Response {
    let (user_id, _role, _st, tenant_id) = match authenticate(&state.db, &headers).await {
        Ok(v) => v,
        Err(e) => return error_response(e),
    };
    let amount = match parse_amount(&body.amount) {
        Ok(a) => a,
        Err(e) => return error_response(e),
    };
    match state
        .db
        .create_deposit(
            &tenant_id,
            &user_id,
            &body.reference,
            amount,
            &body.currency,
        )
        .await
    {
        Ok(d) => (StatusCode::CREATED, Json(deposit_json(&d))).into_response(),
        Err(e) => error_response(e),
    }
}

async fn get_deposit(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Response {
    let (user_id, role, _st, tenant_id) = match authenticate(&state.db, &headers).await {
        Ok(v) => v,
        Err(e) => return error_response(e),
    };
    let d = match state.db.get_deposit(&id, &tenant_id).await {
        Ok(Some(d)) => d,
        Ok(None) => {
            return (StatusCode::NOT_FOUND, Json(json!({ "error": "not found" }))).into_response()
        }
        Err(e) => return error_response(e),
    };
    // Object-level ownership: owner or role with cross-account read.
    if d.user_id != user_id && require_permission(role, Permission::WalletOtherRead).is_err() {
        return (StatusCode::FORBIDDEN, Json(json!({ "error": "forbidden" }))).into_response();
    }
    (StatusCode::OK, Json(deposit_json(&d))).into_response()
}

async fn upload_slip(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Response {
    let (user_id, _role, _st, tenant_id) = match authenticate(&state.db, &headers).await {
        Ok(v) => v,
        Err(e) => return error_response(e),
    };
    let d = match state.db.get_deposit(&id, &tenant_id).await {
        Ok(Some(d)) => d,
        Ok(None) => {
            return (StatusCode::NOT_FOUND, Json(json!({ "error": "not found" }))).into_response()
        }
        Err(e) => return error_response(e),
    };
    if d.user_id != user_id {
        return (StatusCode::FORBIDDEN, Json(json!({ "error": "forbidden" }))).into_response();
    }
    match state.db.upload_deposit_slip(&id, &tenant_id).await {
        Ok(d) => (StatusCode::OK, Json(deposit_json(&d))).into_response(),
        Err(e) => error_response(e),
    }
}

async fn cancel_deposit(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Response {
    let (user_id, _role, _st, tenant_id) = match authenticate(&state.db, &headers).await {
        Ok(v) => v,
        Err(e) => return error_response(e),
    };
    let d = match state.db.get_deposit(&id, &tenant_id).await {
        Ok(Some(d)) => d,
        Ok(None) => {
            return (StatusCode::NOT_FOUND, Json(json!({ "error": "not found" }))).into_response()
        }
        Err(e) => return error_response(e),
    };
    if d.user_id != user_id {
        return (StatusCode::FORBIDDEN, Json(json!({ "error": "forbidden" }))).into_response();
    }
    match state.db.cancel_deposit(&id, &tenant_id).await {
        Ok(d) => (StatusCode::OK, Json(deposit_json(&d))).into_response(),
        Err(e) => error_response(e),
    }
}

// ---------------------------------------------------------------------------
// withdrawals
// ---------------------------------------------------------------------------

#[derive(Deserialize)]
struct WithdrawalCreate {
    amount: String,
    currency: String,
}

async fn create_withdrawal(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<WithdrawalCreate>,
) -> Response {
    let (user_id, _role, _st, tenant_id) = match authenticate(&state.db, &headers).await {
        Ok(v) => v,
        Err(e) => return error_response(e),
    };
    let amount = match parse_amount(&body.amount) {
        Ok(a) => a,
        Err(e) => return error_response(e),
    };
    match state
        .db
        .create_withdrawal(&tenant_id, &user_id, amount, &body.currency)
        .await
    {
        Ok(w) => (StatusCode::CREATED, Json(withdrawal_json(&w))).into_response(),
        Err(e) => error_response(e),
    }
}

async fn get_withdrawal(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Response {
    let (user_id, role, _st, tenant_id) = match authenticate(&state.db, &headers).await {
        Ok(v) => v,
        Err(e) => return error_response(e),
    };
    let w = match state.db.get_withdrawal(&id, &tenant_id).await {
        Ok(Some(w)) => w,
        Ok(None) => {
            return (StatusCode::NOT_FOUND, Json(json!({ "error": "not found" }))).into_response()
        }
        Err(e) => return error_response(e),
    };
    if w.user_id != user_id && require_permission(role, Permission::WalletOtherRead).is_err() {
        return (StatusCode::FORBIDDEN, Json(json!({ "error": "forbidden" }))).into_response();
    }
    (StatusCode::OK, Json(withdrawal_json(&w))).into_response()
}

// ---------------------------------------------------------------------------
// wallet reserve / release
// ---------------------------------------------------------------------------

#[derive(Deserialize)]
struct AmountBody {
    amount: String,
    asset: String,
}

async fn reserve(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Json(body): Json<AmountBody>,
) -> Response {
    let (user_id, _role, _st, tenant_id) = match authenticate(&state.db, &headers).await {
        Ok(v) => v,
        Err(e) => return error_response(e),
    };
    let wallet = match state.db.get_wallet_by_id(&id, &tenant_id).await {
        Ok(Some(w)) => w,
        Ok(None) => {
            return (StatusCode::NOT_FOUND, Json(json!({ "error": "not found" }))).into_response()
        }
        Err(e) => return error_response(e),
    };
    if wallet.user_id != user_id {
        return (StatusCode::FORBIDDEN, Json(json!({ "error": "forbidden" }))).into_response();
    }
    let amount = match parse_amount(&body.amount) {
        Ok(a) => a,
        Err(e) => return error_response(e),
    };
    match state.db.reserve_funds(&id, &body.asset, amount).await {
        Ok(()) => (StatusCode::OK, Json(json!({ "status": "reserved" }))).into_response(),
        Err(e) => error_response(e),
    }
}

async fn release(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Json(body): Json<AmountBody>,
) -> Response {
    let (user_id, _role, _st, tenant_id) = match authenticate(&state.db, &headers).await {
        Ok(v) => v,
        Err(e) => return error_response(e),
    };
    let wallet = match state.db.get_wallet_by_id(&id, &tenant_id).await {
        Ok(Some(w)) => w,
        Ok(None) => {
            return (StatusCode::NOT_FOUND, Json(json!({ "error": "not found" }))).into_response()
        }
        Err(e) => return error_response(e),
    };
    if wallet.user_id != user_id {
        return (StatusCode::FORBIDDEN, Json(json!({ "error": "forbidden" }))).into_response();
    }
    let amount = match parse_amount(&body.amount) {
        Ok(a) => a,
        Err(e) => return error_response(e),
    };
    match state.db.release_funds(&id, &body.asset, amount).await {
        Ok(()) => (StatusCode::OK, Json(json!({ "status": "released" }))).into_response(),
        Err(e) => error_response(e),
    }
}

// ---------------------------------------------------------------------------
// settlement (finance role; internal demo command)
// ---------------------------------------------------------------------------

#[derive(Deserialize)]
struct SettlementLegDto {
    account_id: String,
    user_id: Option<String>,
    asset: String,
    bucket: String,
    delta: i64,
}

#[derive(Deserialize)]
struct SettlementBody {
    #[serde(default)]
    idempotency_key: Option<String>,
    command_type: String,
    legs: Vec<SettlementLegDto>,
}

async fn post_settlement_route(
    State(state): State<AppState>,
    headers: HeaderMap,
    body: Option<Json<SettlementBody>>,
) -> Response {
    let (_uid, role, _st, tenant_id) = match authenticate(&state.db, &headers).await {
        Ok(v) => v,
        Err(e) => return error_response(e),
    };
    // Settlement posts are system/finance — not customer.
    if role == Role::Customer {
        return (StatusCode::FORBIDDEN, Json(json!({ "error": "forbidden" }))).into_response();
    }
    let body = match body {
        Some(Json(b)) => b,
        None => {
            return (
                StatusCode::UNPROCESSABLE_ENTITY,
                Json(json!({ "error": "body required" })),
            )
                .into_response()
        }
    };
    let key = body
        .idempotency_key
        .clone()
        .filter(|k| !k.trim().is_empty())
        .unwrap_or_else(|| uuid::Uuid::new_v4().to_string());

    let mut legs = Vec::new();
    for l in body.legs {
        let bucket = xpay_domain::Bucket::parse(&l.bucket).ok_or_else(|| {
            xpay_domain::DomainError::InvalidConfig {
                field: "bucket",
                reason: l.bucket.clone(),
            }
        });
        let bucket = match bucket {
            Ok(b) => b,
            Err(e) => return error_response(DbError::Domain(e)),
        };
        legs.push(xpay_domain::SettlementLeg {
            account_id: l.account_id,
            user_id: l.user_id,
            asset: l.asset,
            bucket,
            delta: l.delta,
        });
    }

    let cmd = xpay_domain::SettlementCommand {
        idempotency_key: key,
        command_type: body.command_type,
        legs,
        correlation_id: headers
            .get("x-correlation-id")
            .and_then(|v| v.to_str().ok())
            .map(str::to_string),
        event_type: "settlement.posted".into(),
        meta: serde_json::Value::Null,
    };

    match state.db.post_settlement(&tenant_id, &cmd).await {
        Ok(outcome) => {
            let status = if outcome.first_post {
                StatusCode::CREATED
            } else {
                StatusCode::OK
            };
            (
                status,
                Json(json!({
                    "settlement_id": outcome.settlement_id,
                    "ledger_id": outcome.ledger_id,
                    "status": outcome.status,
                    "first_post": outcome.first_post,
                    "entry_ids": outcome.entry_ids,
                })),
            )
                .into_response()
        }
        Err(e) => error_response(e),
    }
}

// ---------------------------------------------------------------------------
// GraphQL — schema.graphql Query only (no mutations per ADR-0001)
// ---------------------------------------------------------------------------

#[derive(Deserialize)]
struct GraphQlBody {
    query: String,
    #[serde(default)]
    variables: Option<serde_json::Value>,
}

async fn graphql(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<GraphQlBody>,
) -> Response {
    let (user_id, role, _st, tenant_id) = match authenticate(&state.db, &headers).await {
        Ok(v) => v,
        Err(e) => return error_response(e),
    };

    // Reject mutations (schema has none).
    let q = body.query.to_lowercase();
    if q.contains("mutation") {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({ "errors": [{ "message": "mutations are not allowed" }] })),
        )
            .into_response();
    }

    let mut data = serde_json::Map::new();

    if body.query.contains("me {") || body.query.contains("me{") {
        // Session profile: always the caller's own row (object-level §30).
        match state.db.get_user_by_id(&user_id).await {
            Ok(Some(u)) => {
                data.insert(
                    "me".into(),
                    json!({
                        "id": u.id,
                        "email": u.email,
                        "displayName": u.display_name,
                        "role": u.role.as_str(),
                        "status": u.status.as_str(),
                    }),
                );
            }
            Ok(None) => {
                data.insert("me".into(), serde_json::Value::Null);
            }
            Err(err) => return error_response(err),
        }
    }

    if body.query.contains("walletBalances") {
        let wallet = match state.db.get_wallet_by_user(&user_id, &tenant_id).await {
            Ok(w) => w,
            Err(e) => return error_response(e),
        };
        let mut balances = Vec::new();
        if let Some(w) = wallet {
            if let Ok(rows) = state.db.get_wallet_balances(&w.id).await {
                for (asset, available, reserved, locked, pending) in rows {
                    balances.push(json!({
                        "currency": asset,
                        "available": available.to_string(),
                        "reserved": reserved.to_string(),
                        "locked": locked.to_string(),
                        "pending": pending.to_string(),
                    }));
                }
            }
        }
        data.insert("walletBalances".into(), json!(balances));
    }

    if body.query.contains("transactionHistory") {
        // Object-level: only the caller's entries (tenant-scoped in SQL).
        let entries = state
            .db
            .ledger_entries_for_user(&tenant_id, &user_id, 100)
            .await
            .unwrap_or_default();
        let list: Vec<serde_json::Value> = entries
            .iter()
            .map(|e| {
                json!({
                    "id": e.id,
                    "settlementId": e.settlement_id,
                    "ledgerId": e.ledger_id,
                    "amount": e.delta.to_string(),
                    "currency": e.asset,
                    "occurredAt": e.created_at,
                })
            })
            .collect();
        data.insert("transactionHistory".into(), json!(list));
    }

    if body.query.contains("settlementStatus") {
        // Extract settlementId from query text or variables.
        let sid = extract_settlement_id(&body.query, body.variables.as_ref());
        let mut found = serde_json::Value::Null;
        if let Some(sid) = sid {
            let mut entries = state
                .db
                .ledger_entries_for_settlement(&sid)
                .await
                .unwrap_or_default();
            entries.retain(|e| e.tenant_id == tenant_id);
            if !entries.is_empty() {
                let owns = entries
                    .iter()
                    .any(|e| e.user_id.as_deref() == Some(user_id.as_str()));
                if owns || role.has(Permission::AuditRead) || role.has(Permission::UserAdminRead) {
                    found = json!({
                        "id": sid,
                        "status": "POSTED",
                        "ledgerId": entries[0].ledger_id.clone(),
                    });
                }
            }
        }
        data.insert("settlementStatus".into(), found);
    }

    (
        StatusCode::OK,
        Json(json!({ "data": serde_json::Value::Object(data) })),
    )
        .into_response()
}

fn extract_settlement_id(query: &str, vars: Option<&serde_json::Value>) -> Option<String> {
    if let Some(v) = vars {
        if let Some(id) = v.get("settlementId").and_then(|x| x.as_str()) {
            return Some(id.to_string());
        }
    }
    // settlementStatus(settlementId: "...")
    let marker = "settlementId";
    let idx = query.find(marker)?;
    let rest = &query[idx + marker.len()..];
    let rest = rest.trim_start().trim_start_matches(':').trim_start();
    let rest = rest.trim_start_matches('"');
    let end = rest.find('"')?;
    let id = &rest[..end];
    if id.is_empty() {
        None
    } else {
        Some(id.to_string())
    }
}

// ---------------------------------------------------------------------------
// SSE — authenticated, ownership-scoped event stream (EVENT-CATALOG §7)
// ---------------------------------------------------------------------------

#[derive(Deserialize)]
struct SseQuery {
    /// Resume: only events after this outbox id (inclusive skip).
    #[serde(default)]
    last_event_id: Option<String>,
}

async fn sse_stream(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<SseQuery>,
) -> Response {
    let (user_id, role, _st, tenant_id) = match authenticate(&state.db, &headers).await {
        Ok(v) => v,
        Err(e) => return error_response(e),
    };

    let allow_all = role != Role::Customer;
    let filter_user = user_id.clone();
    let filter_tenant = tenant_id.clone();
    let db = state.db.clone();
    let last = q.last_event_id.clone();

    // Snapshot-style stream: each poll claims a batch, filters by ownership,
    // yields events, then marks published. Uses futures::stream::unfold so we
    // do not need an extra crate.
    let mut seen: Vec<String> = Vec::new();
    if let Some(lid) = last {
        seen.push(lid);
    }

    let stream = futures::stream::unfold(
        (db, allow_all, filter_user, filter_tenant, seen),
        |(db, allow_all, filter_user, filter_tenant, mut seen)| async move {
            loop {
                tokio::time::sleep(Duration::from_millis(300)).await;
                let batch = match db.claim_outbox(1).await {
                    Ok(b) => b,
                    Err(err) => {
                        tracing::warn!(error = %err, "sse poll failed");
                        continue;
                    }
                };
                let mut events: Vec<Event> = Vec::new();
                for ev in batch {
                    if seen.contains(&ev.id) {
                        let _ = db.mark_outbox_published(&ev.id).await;
                        continue;
                    }
                    seen.push(ev.id.clone());
                    // Own events always; tenant events only for non-customer
                    // roles and only when the payload names the active tenant
                    // (D10: no cross-tenant event stream).
                    if event_visible_to(&ev, &filter_user)
                        || (allow_all && ev.payload.contains(&filter_tenant))
                    {
                        let _ = db.consumer_try_dedup("sse", &ev.id).await;
                        events.push(
                            Event::default()
                                .id(ev.id.clone())
                                .event(ev.event_type.clone())
                                .data(ev.payload.clone()),
                        );
                    }
                    let _ = db.mark_outbox_published(&ev.id).await;
                }
                if !events.is_empty() {
                    let mut iter = events.into_iter();
                    let first = iter.next().expect("non-empty");
                    // Return first event now; rest are lost in this design —
                    // claim batch of 1 to keep unfold simple.
                    return Some((
                        Ok::<Event, Infallible>(first),
                        (db, allow_all, filter_user, filter_tenant, seen),
                    ));
                }
            }
        },
    );

    // Limit to claiming one event per iteration by setting batch size 1 above
    // would be cleaner; with batch 20 we only emit first — fix: claim 1.
    Sse::new(stream).into_response()
}

fn event_visible_to(ev: &ClaimedEvent, user_id: &str) -> bool {
    ev.payload.contains(user_id)
}
