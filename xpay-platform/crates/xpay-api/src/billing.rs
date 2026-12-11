//! Billing routes (Phase 14 plan 02, SAAS-03): plan catalog, per-tenant
//! plan changes, usage metering reads and an invoice preview.
//!
//! The catalog is the **D10-confirmed set** (2026-12-11): free / pro ฿999 /
//! business ฿2,999 per month with monthly count quotas. No payment capture
//! anywhere — demo invoice issuance is authorized (D06 partial), real
//! collection stays D06-gated.

use axum::{
    extract::{Path, State},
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
        // D06 partial approval (2026-12-11): demo invoice issuance —
        // documents only, never a payment path.
        .route(
            "/billing/invoices",
            get(list_invoices).post(create_invoice_route),
        )
        .route("/billing/invoices/{invoice_id}", get(get_invoice_route))
        .route(
            "/billing/invoices/{invoice_id}/issue",
            axum::routing::post(issue_invoice_route),
        )
        .route(
            "/billing/invoices/{invoice_id}/pay",
            axum::routing::post(pay_invoice_route),
        )
        .route(
            "/billing/invoices/{invoice_id}/void",
            axum::routing::post(void_invoice_route),
        )
        .route(
            "/billing/invoices/{invoice_id}/document",
            get(invoice_document),
        )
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

// ---------------------------------------------------------------------------
// Demo invoice issuance (plan 06; D06 PARTIAL approval 2026-12-11:
// documents + manual status only — no payment link, no capture).
// ---------------------------------------------------------------------------

/// Owner/admin gate for billing mutations on the active tenant.
async fn billing_admin(
    state: &AppState,
    tenant_id: &str,
    uid: &str,
) -> Result<xpay_db::MembershipRow, Response> {
    match state.db.get_membership(tenant_id, uid).await {
        Ok(Some(m)) if m.status == "active" && (m.role == "owner" || m.role == "admin") => Ok(m),
        Ok(Some(_)) => {
            Err((StatusCode::FORBIDDEN, Json(json!({ "error": "forbidden" }))).into_response())
        }
        Ok(None) => {
            Err((StatusCode::NOT_FOUND, Json(json!({ "error": "not found" }))).into_response())
        }
        Err(err) => Err(error_response(err)),
    }
}

fn invoice_json(inv: &xpay_db::InvoiceRow) -> serde_json::Value {
    let lines: serde_json::Value =
        serde_json::from_str(&inv.lines_json).unwrap_or_else(|_| json!([]));
    json!({
        "id": inv.id,
        "tenant_id": inv.tenant_id,
        "invoice_number": inv.invoice_number,
        "period_ym": inv.period_ym,
        "plan": inv.plan,
        "status": inv.status,
        "currency": inv.currency,
        "total_satang": inv.total_satang.to_string(),
        "lines": lines,
        "created_by": inv.created_by,
        "created_at": inv.created_at,
        "issued_at": inv.issued_at,
        "paid_at": inv.paid_at,
        "paid_manual_by": inv.paid_manual_by,
        "notes": inv.notes,
        "payment": {
            "capture": "disabled",
            "note": "demo document only — no payment link and no capture (D06 full pending)",
        },
    })
}

#[derive(Deserialize)]
pub struct InvoiceCreateRequest {
    #[serde(default)]
    pub period_ym: Option<String>,
}

/// `POST /billing/invoices` — owner/admin creates a DRAFT for a period,
/// snapshotting plan fee + current usage as line items.
async fn create_invoice_route(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<InvoiceCreateRequest>,
) -> Response {
    let (uid, _role, _st, tenant_id) = match authenticate(&state.db, &headers).await {
        Ok(v) => v,
        Err(err) => return error_response(err),
    };
    if let Err(resp) = billing_admin(&state, &tenant_id, &uid).await {
        return resp;
    }
    let period = body
        .period_ym
        .clone()
        .unwrap_or_else(xpay_db::current_period_ym);
    if !xpay_db::valid_period_ym(&period) {
        return (
            StatusCode::UNPROCESSABLE_ENTITY,
            Json(json!({ "error": "period_ym must be YYYY-MM" })),
        )
            .into_response();
    }
    match state.db.live_invoice_for_period(&tenant_id, &period).await {
        Ok(false) => {}
        Ok(true) => {
            return (
                StatusCode::CONFLICT,
                Json(json!({ "error": "a live invoice already exists for this period" })),
            )
                .into_response()
        }
        Err(err) => return error_response(err),
    }
    let plan_id = match state.db.get_tenant_plan(&tenant_id).await {
        Ok(p) => p,
        Err(err) => return error_response(err),
    };
    let def = xpay_db::plan_def(&plan_id);
    let plan_name = def.map(|d| d.name).unwrap_or(plan_id.as_str());
    let fee = def.map(|d| d.price_satang).unwrap_or(0);

    let mut lines = vec![json!({
        "metric": "plan_fee",
        "label": format!("{plan_name} plan ({period})"),
        "quantity": "1",
        "unit_price_satang": fee.to_string(),
        "total_satang": fee.to_string(),
        "note": null,
    })];
    for metric in [
        "deposits_count",
        "deposits_volume",
        "withdrawals_count",
        "withdrawals_volume",
    ] {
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
            "label": format!("{} ({period})", metric.replace('_', " ")),
            "quantity": value.to_string(),
            "unit_price_satang": null,
            "total_satang": "0",
            "quota": quota.map(|q| q.to_string()),
            "note": "included in plan; overage pricing not enabled (D06 partial)",
        }));
    }
    let lines_json = serde_json::to_string(&lines).unwrap_or_else(|_| "[]".into());

    match state
        .db
        .create_invoice(&tenant_id, &period, &plan_id, fee, &lines_json, &uid)
        .await
    {
        Ok(inv) => (StatusCode::CREATED, Json(invoice_json(&inv))).into_response(),
        Err(err) => error_response(err),
    }
}

/// `GET /billing/invoices` — owner/admin list for the active tenant.
async fn list_invoices(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let (uid, _role, _st, tenant_id) = match authenticate(&state.db, &headers).await {
        Ok(v) => v,
        Err(err) => return error_response(err),
    };
    if let Err(resp) = billing_admin(&state, &tenant_id, &uid).await {
        return resp;
    }
    match state.db.list_invoices(&tenant_id).await {
        Ok(rows) => {
            let invoices: Vec<serde_json::Value> = rows.iter().map(invoice_json).collect();
            (StatusCode::OK, Json(json!({ "invoices": invoices }))).into_response()
        }
        Err(err) => error_response(err),
    }
}

/// Load one invoice of the active tenant (404 when foreign/missing).
async fn load_invoice(
    state: &AppState,
    tenant_id: &str,
    invoice_id: &str,
) -> Result<xpay_db::InvoiceRow, Response> {
    match state.db.get_invoice(invoice_id, tenant_id).await {
        Ok(Some(inv)) => Ok(inv),
        Ok(None) => {
            Err((StatusCode::NOT_FOUND, Json(json!({ "error": "not found" }))).into_response())
        }
        Err(err) => Err(error_response(err)),
    }
}

/// `GET /billing/invoices/{id}` — owner/admin read.
async fn get_invoice_route(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(invoice_id): Path<String>,
) -> Response {
    let (uid, _role, _st, tenant_id) = match authenticate(&state.db, &headers).await {
        Ok(v) => v,
        Err(err) => return error_response(err),
    };
    if let Err(resp) = billing_admin(&state, &tenant_id, &uid).await {
        return resp;
    }
    match load_invoice(&state, &tenant_id, &invoice_id).await {
        Ok(inv) => (StatusCode::OK, Json(invoice_json(&inv))).into_response(),
        Err(resp) => resp,
    }
}

fn wrong_status(actual: &str, wanted: &str) -> Response {
    (
        StatusCode::CONFLICT,
        Json(json!({ "error": format!("invoice is {actual}, expected {wanted}") })),
    )
        .into_response()
}

/// `POST /billing/invoices/{id}/issue` — draft → issued.
async fn issue_invoice_route(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(invoice_id): Path<String>,
) -> Response {
    let (uid, _role, _st, tenant_id) = match authenticate(&state.db, &headers).await {
        Ok(v) => v,
        Err(err) => return error_response(err),
    };
    if let Err(resp) = billing_admin(&state, &tenant_id, &uid).await {
        return resp;
    }
    let inv = match load_invoice(&state, &tenant_id, &invoice_id).await {
        Ok(i) => i,
        Err(resp) => return resp,
    };
    if inv.status != "draft" {
        return wrong_status(&inv.status, "draft");
    }
    match state.db.issue_invoice(&invoice_id, &tenant_id).await {
        Ok(true) => match state.db.get_invoice(&invoice_id, &tenant_id).await {
            Ok(Some(updated)) => (StatusCode::OK, Json(invoice_json(&updated))).into_response(),
            _ => (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "error": "reload failed" })),
            )
                .into_response(),
        },
        Ok(false) => wrong_status("draft", "draft"),
        Err(err) => error_response(err),
    }
}

/// `POST /billing/invoices/{id}/pay` — issued → paid by MANUAL demo
/// marking (actor recorded; never a payment capture).
async fn pay_invoice_route(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(invoice_id): Path<String>,
) -> Response {
    let (uid, _role, _st, tenant_id) = match authenticate(&state.db, &headers).await {
        Ok(v) => v,
        Err(err) => return error_response(err),
    };
    if let Err(resp) = billing_admin(&state, &tenant_id, &uid).await {
        return resp;
    }
    let inv = match load_invoice(&state, &tenant_id, &invoice_id).await {
        Ok(i) => i,
        Err(resp) => return resp,
    };
    if inv.status != "issued" {
        return wrong_status(&inv.status, "issued");
    }
    match state.db.pay_invoice(&invoice_id, &tenant_id, &uid).await {
        Ok(true) => match state.db.get_invoice(&invoice_id, &tenant_id).await {
            Ok(Some(updated)) => (StatusCode::OK, Json(invoice_json(&updated))).into_response(),
            _ => (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "error": "reload failed" })),
            )
                .into_response(),
        },
        Ok(false) => wrong_status("issued", "issued"),
        Err(err) => error_response(err),
    }
}

#[derive(Deserialize)]
pub struct InvoiceVoidRequest {
    pub reason: String,
}

/// `POST /billing/invoices/{id}/void` — draft|issued → void (reason
/// required, stored in notes).
async fn void_invoice_route(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(invoice_id): Path<String>,
    Json(body): Json<InvoiceVoidRequest>,
) -> Response {
    let (uid, _role, _st, tenant_id) = match authenticate(&state.db, &headers).await {
        Ok(v) => v,
        Err(err) => return error_response(err),
    };
    if let Err(resp) = billing_admin(&state, &tenant_id, &uid).await {
        return resp;
    }
    if body.reason.trim().is_empty() {
        return (
            StatusCode::UNPROCESSABLE_ENTITY,
            Json(json!({ "error": "reason must not be empty" })),
        )
            .into_response();
    }
    let inv = match load_invoice(&state, &tenant_id, &invoice_id).await {
        Ok(i) => i,
        Err(resp) => return resp,
    };
    if inv.status != "draft" && inv.status != "issued" {
        return wrong_status(&inv.status, "draft or issued");
    }
    match state
        .db
        .void_invoice(&invoice_id, &tenant_id, body.reason.trim())
        .await
    {
        Ok(true) => match state.db.get_invoice(&invoice_id, &tenant_id).await {
            Ok(Some(updated)) => (StatusCode::OK, Json(invoice_json(&updated))).into_response(),
            _ => (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "error": "reload failed" })),
            )
                .into_response(),
        },
        Ok(false) => wrong_status(&inv.status, "draft or issued"),
        Err(err) => error_response(err),
    }
}

/// `GET /billing/invoices/{id}/document` — plain-text invoice document
/// (the "download"): numbers, lines, total, DEMO footer. Never a payment
/// instrument.
async fn invoice_document(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(invoice_id): Path<String>,
) -> Response {
    let (uid, _role, _st, tenant_id) = match authenticate(&state.db, &headers).await {
        Ok(v) => v,
        Err(err) => return error_response(err),
    };
    if let Err(resp) = billing_admin(&state, &tenant_id, &uid).await {
        return resp;
    }
    let inv = match load_invoice(&state, &tenant_id, &invoice_id).await {
        Ok(i) => i,
        Err(resp) => return resp,
    };
    let tenant_name = state
        .db
        .get_tenant(&tenant_id)
        .await
        .ok()
        .flatten()
        .map(|t| t.name)
        .unwrap_or_else(|| tenant_id.clone());
    let lines: serde_json::Value =
        serde_json::from_str(&inv.lines_json).unwrap_or_else(|_| json!([]));
    let mut doc = String::new();
    doc.push_str("xPay INVOICE (DEMO)\n");
    doc.push_str("====================\n");
    doc.push_str(&format!("Invoice #: {}\n", inv.invoice_number));
    doc.push_str(&format!("Tenant:   {tenant_name} ({})\n", inv.tenant_id));
    doc.push_str(&format!(
        "Period:   {}   Plan: {}\n",
        inv.period_ym, inv.plan
    ));
    doc.push_str(&format!("Status:   {}\n", inv.status));
    doc.push_str(&format!(
        "Created:  {} by {}\n",
        inv.created_at, inv.created_by
    ));
    if let Some(issued) = &inv.issued_at {
        doc.push_str(&format!("Issued:   {issued}\n"));
    }
    if let Some(paid) = &inv.paid_at {
        doc.push_str(&format!(
            "Paid:     {paid} (MANUAL demo marking by {})\n",
            inv.paid_manual_by.as_deref().unwrap_or("-")
        ));
    }
    if let Some(notes) = &inv.notes {
        doc.push_str(&format!("Notes:    {notes}\n"));
    }
    doc.push_str("\nLine items:\n");
    if let Some(arr) = lines.as_array() {
        for line in arr {
            let metric = line["metric"].as_str().unwrap_or("-");
            let label = line["label"].as_str().unwrap_or(metric);
            let qty = line["quantity"].as_str().unwrap_or("-");
            let total = line["total_satang"].as_str().unwrap_or("0");
            doc.push_str(&format!("  {label:<44} qty={qty:<8} {total} satang\n"));
        }
    }
    doc.push_str(&format!(
        "\nTOTAL: {} satang {}\n\n",
        inv.total_satang, inv.currency
    ));
    doc.push_str("DEMO DOCUMENT — no payment link, no capture (D06 full pending).\n");
    (
        StatusCode::OK,
        [(
            axum::http::header::CONTENT_TYPE,
            "text/plain; charset=utf-8",
        )],
        doc,
    )
        .into_response()
}
