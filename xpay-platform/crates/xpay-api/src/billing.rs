//! Billing routes (Phase 14 plan 02, SAAS-03): plan catalog, per-tenant
//! plan changes, usage metering reads and an invoice preview.
//!
//! The catalog is the **provisional D10 set** (owner confirmation pending):
//! free / pro ฿999 / business ฿2,999 per month with monthly count quotas.
//! No payment capture anywhere — collection is D06-gated.

use axum::{
    extract::State,
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    routing::get,
    Json, Router,
};
use serde::Deserialize;
use serde_json::json;

use crate::auth::{authenticate, error_response, AppState};

/// Build the billing routes around the shared app state.
pub fn billing_routes() -> Router<AppState> {
    Router::new()
        .route("/billing/plan", get(get_plan).put(put_plan))
        .route("/billing/usage", get(get_usage))
        .route("/billing/invoice-preview", get(invoice_preview))
}

fn plan_json(def: &xpay_db::PlanDef) -> serde_json::Value {
    json!({
        "id": def.id,
        "name": def.name,
        "price_satang": def.price_satang.to_string(),
        "currency": "THB",
        "quotas": def
            .quotas
            .iter()
            .map(|(m, l)| (m.to_string(), json!(l.to_string())))
            .collect::<serde_json::Map<String, serde_json::Value>>(),
    })
}

/// `GET /billing/plan` — the active tenant's plan plus the full catalog.
async fn get_plan(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let (_uid, _role, _st, tenant_id) = match authenticate(&state.db, &headers).await {
        Ok(v) => v,
        Err(err) => return error_response(err),
    };
    let plan_id = match state.db.get_tenant_plan(&tenant_id).await {
        Ok(p) => p,
        Err(err) => return error_response(err),
    };
    let current = xpay_db::plan_def(&plan_id);
    let catalog: Vec<serde_json::Value> = xpay_db::PLANS.iter().map(plan_json).collect();
    let current_json = current.map(plan_json).unwrap_or_else(|| {
        json!({ "id": plan_id, "name": plan_id, "price_satang": "0", "currency": "THB", "quotas": {} })
    });
    (
        StatusCode::OK,
        Json(json!({ "tenant_id": tenant_id, "plan": current_json, "catalog": catalog })),
    )
        .into_response()
}

#[derive(Deserialize)]
pub struct PlanPutRequest {
    pub plan: String,
}

/// `PUT /billing/plan` — owner/admin of the active tenant switches plan
/// (demo: direct switch, audit-logged; no invoice is issued here).
async fn put_plan(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<PlanPutRequest>,
) -> Response {
    let (uid, _role, _st, tenant_id) = match authenticate(&state.db, &headers).await {
        Ok(v) => v,
        Err(err) => return error_response(err),
    };
    // Membership role gate: only owner/admin may change billing.
    let membership = match state.db.get_membership(&tenant_id, &uid).await {
        Ok(Some(m)) if m.status == "active" => m,
        Ok(_) => {
            return (StatusCode::NOT_FOUND, Json(json!({ "error": "not found" }))).into_response()
        }
        Err(err) => return error_response(err),
    };
    if membership.role != "owner" && membership.role != "admin" {
        return (StatusCode::FORBIDDEN, Json(json!({ "error": "forbidden" }))).into_response();
    }
    if xpay_db::plan_def(&body.plan).is_none() {
        return (
            StatusCode::UNPROCESSABLE_ENTITY,
            Json(json!({ "error": "unknown plan", "catalog": xpay_db::PLANS.iter().map(|p| p.id).collect::<Vec<_>>() })),
        )
            .into_response();
    }
    match state.db.set_tenant_plan(&tenant_id, &body.plan, &uid).await {
        Ok(()) => {
            let def = xpay_db::plan_def(&body.plan).expect("validated above");
            (
                StatusCode::OK,
                Json(json!({ "tenant_id": tenant_id, "plan": plan_json(def) })),
            )
                .into_response()
        }
        Err(err) => error_response(err),
    }
}

const METERED: &[(&str, &str)] = &[
    ("deposits_count", "deposits_count"),
    ("deposits_volume", "deposits_volume"),
    ("withdrawals_count", "withdrawals_count"),
    ("withdrawals_volume", "withdrawals_volume"),
];

/// `GET /billing/usage` — current-period counters vs plan quota.
async fn get_usage(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let (_uid, _role, _st, tenant_id) = match authenticate(&state.db, &headers).await {
        Ok(v) => v,
        Err(err) => return error_response(err),
    };
    let period = xpay_db::current_period_ym();
    let mut metrics = serde_json::Map::new();
    for (metric, _) in METERED {
        let value = match state.db.get_usage(&tenant_id, &period, metric).await {
            Ok(v) => v,
            Err(err) => return error_response(err),
        };
        let quota = match state.db.quota_limit(&tenant_id, metric).await {
            Ok(q) => q,
            Err(err) => return error_response(err),
        };
        metrics.insert(
            metric.to_string(),
            json!({
                "value": value.to_string(),
                "quota": quota.map(|q| q.to_string()),
            }),
        );
    }
    let plan_id = match state.db.get_tenant_plan(&tenant_id).await {
        Ok(p) => p,
        Err(err) => return error_response(err),
    };
    (
        StatusCode::OK,
        Json(json!({
            "tenant_id": tenant_id,
            "period_ym": period,
            "plan": plan_id,
            "metrics": serde_json::Value::Object(metrics),
        })),
    )
        .into_response()
}

/// `GET /billing/invoice-preview` — invoicing inputs for the current
/// period: plan fee plus metered quantities. No overage pricing yet (D10
/// catalog confirmation pending); no payment is attempted (D06).
async fn invoice_preview(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let (_uid, _role, _st, tenant_id) = match authenticate(&state.db, &headers).await {
        Ok(v) => v,
        Err(err) => return error_response(err),
    };
    let period = xpay_db::current_period_ym();
    let plan_id = match state.db.get_tenant_plan(&tenant_id).await {
        Ok(p) => p,
        Err(err) => return error_response(err),
    };
    let def = xpay_db::plan_def(&plan_id);
    let mut lines = Vec::new();
    for (metric, _) in METERED {
        let value = match state.db.get_usage(&tenant_id, &period, metric).await {
            Ok(v) => v,
            Err(err) => return error_response(err),
        };
        let quota = match state.db.quota_limit(&tenant_id, metric).await {
            Ok(q) => q,
            Err(err) => return error_response(err),
        };
        lines.push(json!({
            "metric": metric,
            "quantity": value.to_string(),
            "quota": quota.map(|q| q.to_string()),
            "unit_price_satang": null,
            "note": "included in plan; overage pricing pending D10",
        }));
    }
    let fee = def.map(|d| d.price_satang).unwrap_or(0);
    (
        StatusCode::OK,
        Json(json!({
            "tenant_id": tenant_id,
            "period_ym": period,
            "plan": plan_id,
            "plan_fee_satang": fee.to_string(),
            "currency": "THB",
            "lines": lines,
            "total_satang": fee.to_string(),
            "note": "preview only — no invoice issued and no payment captured (D06)",
        })),
    )
        .into_response()
}
