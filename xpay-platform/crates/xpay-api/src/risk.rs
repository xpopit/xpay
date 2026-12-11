//! KYC/risk routes (Phase 03 slice 4): the review queue, audited
//! decisions, and freeze/recovery with maker-checker evidence.
//!
//! **Test-data only while D06 is open** (03-01-PLAN): submission records a
//! workflow state — no identity documents are stored or verified. Every
//! mutation requires a non-empty reason and lands in `risk_events` with
//! the actor (the maker-checker record). All reads/writes are scoped to
//! the caller's active tenant (X-Tenant-ID or default).

use axum::{
    extract::{Path, State},
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    routing::{get, post},
    Json, Router,
};
use serde::Deserialize;
use serde_json::json;

use crate::auth::{authenticate, error_response, AppState};

/// Build the KYC/risk routes around the shared app state.
pub fn risk_routes() -> Router<AppState> {
    Router::new()
        .route("/kyc/submit", post(kyc_submit))
        .route("/admin/kyc/queue", get(kyc_queue))
        .route("/admin/kyc/{user_id}/decision", post(kyc_decision))
        .route("/risk/freeze/{user_id}", post(risk_freeze))
        .route("/risk/unfreeze/{user_id}", post(risk_unfreeze))
        .route("/risk/events", get(risk_events))
}

/// Role must hold at least one of `perms`.
fn require_any(
    role: xpay_domain::Role,
    perms: &[xpay_domain::Permission],
) -> Result<(), DbErrorLocal> {
    if perms.iter().any(|p| role.has(*p)) {
        Ok(())
    } else {
        Err(xpay_db::DbError::Domain(
            xpay_domain::DomainError::PermissionDenied,
        ))
    }
}

type DbErrorLocal = xpay_db::DbError;

#[derive(Deserialize)]
pub struct DecisionRequest {
    pub decision: String,
    pub reason: String,
}

#[derive(Deserialize)]
pub struct ReasonRequest {
    pub reason: String,
}

fn reason_or_422(reason: &str) -> Result<(), Response> {
    if reason.trim().is_empty() {
        Err((
            StatusCode::UNPROCESSABLE_ENTITY,
            Json(json!({ "error": "reason must not be empty" })),
        )
            .into_response())
    } else {
        Ok(())
    }
}

/// `POST /kyc/submit` — the account holder submits their own review
/// (unsubmitted|rejected → pending) inside the active tenant.
async fn kyc_submit(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let (uid, _role, _st, tenant_id) = match authenticate(&state.db, &headers).await {
        Ok(v) => v,
        Err(err) => return error_response(err),
    };
    match state.db.submit_kyc(&tenant_id, &uid).await {
        Ok(true) => (StatusCode::OK, Json(json!({ "kyc_status": "pending" }))).into_response(),
        Ok(false) => (
            StatusCode::CONFLICT,
            Json(json!({ "error": "already pending or approved" })),
        )
            .into_response(),
        Err(err) => error_response(err),
    }
}

/// `GET /admin/kyc/queue` — pending reviews among the active tenant's
/// members (UserAdminRead: operator/auditor).
async fn kyc_queue(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let (_uid, role, _st, tenant_id) = match authenticate(&state.db, &headers).await {
        Ok(v) => v,
        Err(err) => return error_response(err),
    };
    if let Err(err) = require_any(role, &[xpay_domain::Permission::UserAdminRead]) {
        return error_response(err);
    }
    match state.db.kyc_queue(&tenant_id, 100).await {
        Ok(rows) => {
            let queue: Vec<serde_json::Value> = rows
                .iter()
                .map(|r| {
                    json!({
                        "user_id": r.user_id,
                        "email": r.email,
                        "display_name": r.display_name,
                        "kyc_status": r.kyc_status,
                        "created_at": r.created_at,
                    })
                })
                .collect();
            (StatusCode::OK, Json(json!({ "queue": queue }))).into_response()
        }
        Err(err) => error_response(err),
    }
}

/// `POST /admin/kyc/{user_id}/decision` — approve/reject a pending review
/// (UserAdminWrite: operator only). Target must be a member of the active
/// tenant; reason is mandatory and audited.
async fn kyc_decision(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(user_id): Path<String>,
    Json(body): Json<DecisionRequest>,
) -> Response {
    let (uid, role, _st, tenant_id) = match authenticate(&state.db, &headers).await {
        Ok(v) => v,
        Err(err) => return error_response(err),
    };
    if let Err(err) = require_any(role, &[xpay_domain::Permission::UserAdminWrite]) {
        return error_response(err);
    }
    if let Err(resp) = reason_or_422(&body.reason) {
        return resp;
    }
    // Target must be an active member of the active tenant (404 hides
    // everyone else).
    match state.db.get_membership(&tenant_id, &user_id).await {
        Ok(Some(m)) if m.status == "active" => {}
        _ => return (StatusCode::NOT_FOUND, Json(json!({ "error": "not found" }))).into_response(),
    }
    match state
        .db
        .set_kyc_decision(&tenant_id, &user_id, &body.decision, &body.reason, &uid)
        .await
    {
        Ok(true) => (
            StatusCode::OK,
            Json(json!({ "user_id": user_id, "kyc_status": body.decision })),
        )
            .into_response(),
        Ok(false) => (
            StatusCode::CONFLICT,
            Json(json!({ "error": "review is not pending" })),
        )
            .into_response(),
        Err(err) => error_response(err),
    }
}

/// `POST /risk/freeze/{user_id}` — audited freeze (UserAdminWrite).
/// Target: active member of the active tenant; self-freeze forbidden;
/// reason mandatory; already-frozen → 409.
async fn risk_freeze(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(user_id): Path<String>,
    Json(body): Json<ReasonRequest>,
) -> Response {
    let (uid, role, _st, tenant_id) = match authenticate(&state.db, &headers).await {
        Ok(v) => v,
        Err(err) => return error_response(err),
    };
    if let Err(err) = require_any(role, &[xpay_domain::Permission::UserAdminWrite]) {
        return error_response(err);
    }
    if let Err(resp) = reason_or_422(&body.reason) {
        return resp;
    }
    match state
        .db
        .freeze_user_risk(&tenant_id, &user_id, &uid, &body.reason)
        .await
    {
        Ok(()) => (
            StatusCode::OK,
            Json(json!({ "user_id": user_id, "status": "frozen" })),
        )
            .into_response(),
        Err(err) => error_response(err),
    }
}

/// `POST /risk/unfreeze/{user_id}` — audited recovery (UserAdminWrite).
/// Maker-checker: the actor must differ from the operator who froze
/// (→ 403); the previous status is restored from the freeze event.
async fn risk_unfreeze(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(user_id): Path<String>,
    Json(body): Json<ReasonRequest>,
) -> Response {
    let (uid, role, _st, tenant_id) = match authenticate(&state.db, &headers).await {
        Ok(v) => v,
        Err(err) => return error_response(err),
    };
    if let Err(err) = require_any(role, &[xpay_domain::Permission::UserAdminWrite]) {
        return error_response(err);
    }
    if let Err(resp) = reason_or_422(&body.reason) {
        return resp;
    }
    match state
        .db
        .unfreeze_user_risk(&tenant_id, &user_id, &uid, &body.reason)
        .await
    {
        Ok(()) => (
            StatusCode::OK,
            Json(json!({ "user_id": user_id, "status": "restored" })),
        )
            .into_response(),
        Err(err) => error_response(err),
    }
}

/// `GET /risk/events` — the tenant's audit trail (UserAdminRead or
/// AuditRead), newest first.
async fn risk_events(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let (_uid, role, _st, tenant_id) = match authenticate(&state.db, &headers).await {
        Ok(v) => v,
        Err(err) => return error_response(err),
    };
    if let Err(err) = require_any(
        role,
        &[
            xpay_domain::Permission::UserAdminRead,
            xpay_domain::Permission::AuditRead,
        ],
    ) {
        return error_response(err);
    }
    match state.db.list_risk_events(&tenant_id, 100).await {
        Ok(rows) => {
            let events: Vec<serde_json::Value> = rows
                .iter()
                .map(|e| {
                    json!({
                        "id": e.id,
                        "user_id": e.user_id,
                        "action": e.action,
                        "from_status": e.from_status,
                        "to_status": e.to_status,
                        "reason": e.reason,
                        "actor_user_id": e.actor_user_id,
                        "created_at": e.created_at,
                    })
                })
                .collect();
            (StatusCode::OK, Json(json!({ "events": events }))).into_response()
        }
        Err(err) => error_response(err),
    }
}
