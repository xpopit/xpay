//! Tenancy extension routes (Phase 14 plans 03/04): member add/remove,
//! white-label tenant settings, and custom-domain ownership verification
//! via DNS TXT records (D10 provisional method — pending confirmation).
//!
//! Every handler resolves the caller through [`authenticate`] (active
//! tenant + membership), hides foreign tenants as 404, and gates mutations
//! on the `owner`/`admin` membership role.

use async_trait::async_trait;
use axum::{
    extract::{Path, State},
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    routing::{delete, get, post},
    Json, Router,
};
use serde::Deserialize;
use serde_json::{json, Value};

use crate::auth::{authenticate, error_response, tenant_json, AppState};

/// Build the tenancy extension routes (merged into the app router).
///
/// Note: `GET /tenants/{id}/members` is registered here together with its
/// `POST` sibling so one router owns the path (axum rejects overlapping
/// paths across `merge`).
pub fn tenancy_routes() -> Router<AppState> {
    Router::new()
        .route("/tenants/{id}", get(get_tenant).patch(patch_tenant))
        .route(
            "/tenants/{id}/members",
            get(crate::auth::list_tenant_members_route).post(add_member_route),
        )
        .route(
            "/tenants/{id}/members/{user_id}",
            delete(remove_member_route),
        )
        .route(
            "/tenants/{id}/domains",
            get(list_domains).post(create_domain),
        )
        .route("/tenants/{id}/domains/{domain}/verify", post(verify_domain))
        .route(
            "/tenants/{id}/domains/{domain}",
            delete(delete_domain_route),
        )
        .route(
            "/tenants/{id}/invites",
            get(list_invites_route).post(create_invite_route),
        )
        .route(
            "/tenants/{id}/invites/{invite_id}",
            delete(revoke_invite_route),
        )
        .route("/invites/accept", post(accept_invite_route))
}

// ---------------------------------------------------------------------------
// Invites (plan 05) — invite-link pattern: raw token returned once to the
// inviter; DB keeps only the SHA-256 hash; system delivery (e-mail/SMS) is
// the owner-decided channel that plugs into InviteNotifier.
// ---------------------------------------------------------------------------

/// Invite token lifetime (7 days).
pub const INVITE_TTL_SECONDS: i64 = 7 * 24 * 3600;

/// Delivery seam for system-sent invites (owner decision 2026-12-11:
/// e-mail). Implementations receive the raw token exactly once; the dev
/// implementation never logs it.
#[async_trait]
pub trait InviteNotifier: Send + Sync {
    async fn invite_created(&self, email: &str, tenant_id: &str, token: &str);
}

/// Dev/no-op notifier: observability only, no provider wired, no secret.
pub struct DevNotifier;

#[async_trait]
impl InviteNotifier for DevNotifier {
    async fn invite_created(&self, email: &str, tenant_id: &str, _token: &str) {
        tracing::info!(
            email,
            tenant_id,
            "invite created — token returned once to the inviter (dev notifier sends nothing)"
        );
    }
}

/// Plain-text body for an invite e-mail. Pure so tests can lock it down
/// without a network or env vars.
pub fn invite_email_body(tenant_id: &str, token: &str, base_url: Option<&str>) -> String {
    match base_url {
        Some(base) => format!(
            "You have been invited to join a workspace on xPay.\n\n\
             Accept the invite (you must be signed in with this e-mail address):\n\
             {base}/invites/accept?token={token}\n\n\
             Or call POST /invites/accept with {{\"token\": \"{token}\"}}.\n\
             The link expires in 7 days. Tenant: {tenant_id}.\n"
        ),
        None => format!(
            "You have been invited to join a workspace on xPay.\n\n\
             Accept the invite (you must be signed in with this e-mail address) by calling:\n\
             POST /invites/accept with {{\"token\": \"{token}\"}}\n\n\
             The token expires in 7 days. Tenant: {tenant_id}.\n"
        ),
    }
}

/// E-mail notifier: sends through the SMTP relay configured by
/// `XPAY_SMTP_HOST` (+ optional `XPAY_SMTP_PORT`, `XPAY_SMTP_USERNAME`,
/// `XPAY_SMTP_PASSWORD`, `XPAY_EMAIL_FROM`, `XPAY_APP_BASE_URL`).
/// Absent configuration → [`EmailNotifier::from_env`] returns `None` and
/// the app falls back to [`DevNotifier`].
pub struct EmailNotifier {
    from: String,
    transport: lettre::AsyncSmtpTransport<lettre::Tokio1Executor>,
}

impl EmailNotifier {
    pub fn from_env() -> Option<Self> {
        let host = std::env::var("XPAY_SMTP_HOST")
            .ok()
            .filter(|h| !h.is_empty())?;
        let port: u16 = std::env::var("XPAY_SMTP_PORT")
            .ok()
            .and_then(|p| p.parse().ok())
            .unwrap_or(587);
        let from = std::env::var("XPAY_EMAIL_FROM")
            .unwrap_or_else(|_| "xPay <noreply@xpay.local>".to_string());
        let mut builder =
            lettre::AsyncSmtpTransport::<lettre::Tokio1Executor>::starttls_relay(&host)
                .ok()?
                .port(port);
        if let (Ok(user), Ok(pass)) = (
            std::env::var("XPAY_SMTP_USERNAME"),
            std::env::var("XPAY_SMTP_PASSWORD"),
        ) {
            if !user.is_empty() {
                builder = builder.credentials(
                    lettre::transport::smtp::authentication::Credentials::new(user, pass),
                );
            }
        }
        Some(Self {
            from,
            transport: builder.build(),
        })
    }
}

#[async_trait]
impl InviteNotifier for EmailNotifier {
    async fn invite_created(&self, email: &str, tenant_id: &str, token: &str) {
        let base = std::env::var("XPAY_APP_BASE_URL").ok();
        let body = invite_email_body(tenant_id, token, base.as_deref());
        let to: Result<lettre::message::Mailbox, _> = format!("<{email}>").parse();
        let from: Result<lettre::message::Mailbox, _> = self.from.parse();
        let (Ok(to), Ok(from)) = (to, from) else {
            tracing::warn!(email, "invite e-mail address or sender failed to parse");
            return;
        };
        let message = match lettre::Message::builder()
            .from(from)
            .to(to)
            .subject("You have been invited to xPay")
            .header(lettre::message::header::ContentType::TEXT_PLAIN)
            .body(body)
        {
            Ok(m) => m,
            Err(err) => {
                tracing::warn!(error = %err, "invite e-mail build failed");
                return;
            }
        };
        // Delivery failure must never undo the invite (the token was
        // already returned to the inviter) — log and move on.
        use lettre::AsyncTransport;
        if let Err(err) = self.transport.send(message).await {
            tracing::warn!(error = %err, "invite e-mail send failed");
        } else {
            tracing::info!(email, tenant_id, "invite e-mail sent");
        }
    }
}

fn invite_json(i: &xpay_db::InviteRow) -> Value {
    json!({
        "id": i.id,
        "tenant_id": i.tenant_id,
        "email": i.email,
        "role": i.role,
        "status": i.status,
        "expires_at": i.expires_at,
        "created_at": i.created_at,
        "invited_by": i.invited_by,
        "accepted_at": i.accepted_at,
        "accepted_user_id": i.accepted_user_id,
    })
}

#[derive(Deserialize)]
pub struct CreateInviteRequest {
    pub email: String,
    #[serde(default = "default_invite_role")]
    pub role: String,
}

fn default_invite_role() -> String {
    "member".into()
}

/// `POST /tenants/{id}/invites` — owner/admin invites an e-mail with a
/// tenant role. The raw token is returned **once** here; the DB stores the
/// hash only.
async fn create_invite_route(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(tenant_id): Path<String>,
    Json(body): Json<CreateInviteRequest>,
) -> Response {
    let (uid, _role, _st, _tenant) = match authenticate(&state.db, &headers).await {
        Ok(v) => v,
        Err(err) => return error_response(err),
    };
    if let Err(resp) = require_admin(&state, &tenant_id, &uid).await {
        return resp;
    }
    let email = body.email.trim().to_lowercase();
    if !email.contains('@') || email.len() > 254 {
        return (
            StatusCode::UNPROCESSABLE_ENTITY,
            Json(json!({ "error": "email must look like an address" })),
        )
            .into_response();
    }
    // Already an active member → 409 (use member removal, not an invite).
    if let Ok(Some(u)) = state.db.get_user_by_email(&email).await {
        if let Ok(Some(m)) = state.db.get_membership(&tenant_id, &u.id).await {
            if m.status == "active" {
                return (
                    StatusCode::CONFLICT,
                    Json(json!({ "error": "already an active member" })),
                )
                    .into_response();
            }
        }
    }
    let (raw, hash) = xpay_db::new_token();
    let expires = chrono::Utc::now()
        .checked_add_signed(chrono::Duration::seconds(INVITE_TTL_SECONDS))
        .expect("expiry")
        .to_rfc3339();
    match state
        .db
        .create_invite(&tenant_id, &email, &body.role, &uid, &hash, &expires)
        .await
    {
        Ok(invite) => {
            state
                .notifier
                .invite_created(&email, &tenant_id, &raw)
                .await;
            (
                StatusCode::CREATED,
                Json(json!({
                    "invite": invite_json(&invite),
                    // Returned exactly once — deliver out-of-band.
                    "token": raw,
                    "delivery": "forward this token to the invitee; system e-mail/SMS delivery is pending the owner's channel decision (D10 family)",
                })),
            )
                .into_response()
        }
        Err(err) => error_response(err),
    }
}

/// `GET /tenants/{id}/invites` — owner/admin listing; never includes the
/// token hash.
async fn list_invites_route(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(tenant_id): Path<String>,
) -> Response {
    let (uid, _role, _st, _tenant) = match authenticate(&state.db, &headers).await {
        Ok(v) => v,
        Err(err) => return error_response(err),
    };
    if let Err(resp) = require_admin(&state, &tenant_id, &uid).await {
        return resp;
    }
    match state.db.list_invites(&tenant_id).await {
        Ok(rows) => {
            let invites: Vec<Value> = rows.iter().map(invite_json).collect();
            (StatusCode::OK, Json(json!({ "invites": invites }))).into_response()
        }
        Err(err) => error_response(err),
    }
}

/// `DELETE /tenants/{id}/invites/{invite_id}` — owner/admin revoke;
/// idempotent on an already-revoked row, 409 when already accepted.
async fn revoke_invite_route(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((tenant_id, invite_id)): Path<(String, String)>,
) -> Response {
    let (uid, _role, _st, _tenant) = match authenticate(&state.db, &headers).await {
        Ok(v) => v,
        Err(err) => return error_response(err),
    };
    if let Err(resp) = require_admin(&state, &tenant_id, &uid).await {
        return resp;
    }
    match state.db.revoke_invite(&tenant_id, &invite_id).await {
        Ok(None) => (StatusCode::NOT_FOUND, Json(json!({ "error": "not found" }))).into_response(),
        Ok(Some(invite)) if invite.status == "accepted" => (
            StatusCode::CONFLICT,
            Json(json!({ "error": "invite already accepted — remove the member instead" })),
        )
            .into_response(),
        Ok(Some(invite)) => (
            StatusCode::OK,
            Json(json!({ "invite": invite_json(&invite) })),
        )
            .into_response(),
        Err(err) => error_response(err),
    }
}

#[derive(Deserialize)]
pub struct AcceptInviteRequest {
    pub token: String,
}

/// `POST /invites/accept` — the authenticated caller redeems a token;
/// the invite e-mail must match the caller's e-mail. Unknown, revoked,
/// expired or mismatched tokens all fail as one 401 (no oracle); an
/// already-accepted token is 409.
async fn accept_invite_route(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<AcceptInviteRequest>,
) -> Response {
    let (uid, _role, _st, _tenant) = match authenticate(&state.db, &headers).await {
        Ok(v) => v,
        Err(err) => return error_response(err),
    };
    let user = match state.db.get_user_by_id(&uid).await {
        Ok(Some(u)) => u,
        Ok(None) => {
            return (StatusCode::NOT_FOUND, Json(json!({ "error": "not found" }))).into_response()
        }
        Err(err) => return error_response(err),
    };
    let hash = xpay_db::hash_token(body.token.trim());
    match state.db.accept_invite(&hash, &uid, &user.email).await {
        Ok(invite) => (
            StatusCode::OK,
            Json(json!({
                "tenant_id": invite.tenant_id,
                "role": invite.role,
                "status": "accepted",
                "invite_id": invite.id,
            })),
        )
            .into_response(),
        Err(err) => error_response(err),
    }
}

// ---------------------------------------------------------------------------
// Membership helpers
// ---------------------------------------------------------------------------

/// Caller's membership in the path tenant: `None` → 404 (hidden), and the
/// returned membership when present.
async fn require_membership(
    state: &AppState,
    tenant_id: &str,
    user_id: &str,
) -> Result<xpay_db::MembershipRow, Response> {
    match state.db.get_membership(tenant_id, user_id).await {
        Ok(Some(m)) if m.status == "active" => Ok(m),
        Ok(_) => {
            Err((StatusCode::NOT_FOUND, Json(json!({ "error": "not found" }))).into_response())
        }
        Err(err) => Err(error_response(err)),
    }
}

/// Owner/admin gate on top of [`require_membership`].
async fn require_admin(
    state: &AppState,
    tenant_id: &str,
    user_id: &str,
) -> Result<xpay_db::MembershipRow, Response> {
    let m = require_membership(state, tenant_id, user_id).await?;
    if m.role == "owner" || m.role == "admin" {
        Ok(m)
    } else {
        Err((StatusCode::FORBIDDEN, Json(json!({ "error": "forbidden" }))).into_response())
    }
}

// ---------------------------------------------------------------------------
// Tenant read + white-label settings
// ---------------------------------------------------------------------------

fn settings_value(t: &xpay_db::TenantRow) -> Value {
    serde_json::from_str(&t.settings_json).unwrap_or_else(|_| json!({}))
}

/// `GET /tenants/{id}` — member-readable tenant row incl. settings.
async fn get_tenant(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(tenant_id): Path<String>,
) -> Response {
    let (uid, _role, _st, _tenant) = match authenticate(&state.db, &headers).await {
        Ok(v) => v,
        Err(err) => return error_response(err),
    };
    if let Err(resp) = require_membership(&state, &tenant_id, &uid).await {
        return resp;
    }
    match state.db.get_tenant(&tenant_id).await {
        Ok(Some(t)) => {
            let mut body = tenant_json(&t, "");
            if let Value::Object(map) = &mut body {
                map.insert("settings".into(), settings_value(&t));
            }
            (StatusCode::OK, Json(body)).into_response()
        }
        Ok(None) => (StatusCode::NOT_FOUND, Json(json!({ "error": "not found" }))).into_response(),
        Err(err) => error_response(err),
    }
}

#[derive(Deserialize)]
pub struct TenantPatchRequest {
    #[serde(default)]
    name: Option<String>,
    #[serde(default)]
    settings: Option<Value>,
}

/// Validate a white-label settings object. Returns the normalized object
/// or a human-readable reason (→ 422).
fn validate_settings(raw: &Value) -> Result<Value, String> {
    let obj = raw
        .as_object()
        .ok_or_else(|| "settings must be a JSON object".to_string())?;
    let allowed = ["logo_url", "theme", "primary_color", "support_email"];
    for key in obj.keys() {
        if !allowed.contains(&key.as_str()) {
            return Err(format!("unknown setting {key}"));
        }
    }
    if let Some(url) = obj.get("logo_url") {
        let url = url.as_str().ok_or("logo_url must be a string")?;
        if !(url.starts_with("https://") || url.starts_with("http://")) || url.len() > 512 {
            return Err("logo_url must be an http(s) URL of at most 512 chars".into());
        }
    }
    if let Some(theme) = obj.get("theme") {
        let theme = theme.as_str().ok_or("theme must be a string")?;
        if !matches!(theme, "light" | "dark") {
            return Err("theme must be light or dark".into());
        }
    }
    if let Some(color) = obj.get("primary_color") {
        let color = color.as_str().ok_or("primary_color must be a string")?;
        let hex = color.strip_prefix('#').unwrap_or("");
        let ok = hex.len() == 6 && hex.chars().all(|c| c.is_ascii_hexdigit());
        if !ok {
            return Err("primary_color must be #rrggbb".into());
        }
    }
    if let Some(email) = obj.get("support_email") {
        let email = email.as_str().ok_or("support_email must be a string")?;
        if !email.contains('@') || !email.contains('.') || email.len() > 254 {
            return Err("support_email must look like an e-mail address".into());
        }
    }
    Ok(raw.clone())
}

/// `PATCH /tenants/{id}` — owner/admin updates name and/or white-label
/// settings (merged key-by-key into the stored JSON).
async fn patch_tenant(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(tenant_id): Path<String>,
    Json(body): Json<TenantPatchRequest>,
) -> Response {
    let (uid, _role, _st, _tenant) = match authenticate(&state.db, &headers).await {
        Ok(v) => v,
        Err(err) => return error_response(err),
    };
    if let Err(resp) = require_admin(&state, &tenant_id, &uid).await {
        return resp;
    }
    let t = match state.db.get_tenant(&tenant_id).await {
        Ok(Some(t)) => t,
        Ok(None) => {
            return (StatusCode::NOT_FOUND, Json(json!({ "error": "not found" }))).into_response()
        }
        Err(err) => return error_response(err),
    };

    let mut name = t.name.clone();
    if let Some(n) = body.name.as_deref() {
        let n = n.trim();
        if n.is_empty() || n.len() > 128 {
            return (
                StatusCode::UNPROCESSABLE_ENTITY,
                Json(json!({ "error": "name must be 1..=128 characters" })),
            )
                .into_response();
        }
        name = n.to_string();
    }

    let mut settings = settings_value(&t);
    if let Some(incoming) = body.settings {
        let validated = match validate_settings(&incoming) {
            Ok(v) => v,
            Err(reason) => {
                return (
                    StatusCode::UNPROCESSABLE_ENTITY,
                    Json(json!({ "error": reason })),
                )
                    .into_response()
            }
        };
        if let (Value::Object(existing), Value::Object(patch)) = (&mut settings, validated) {
            for (k, v) in patch {
                existing.insert(k, v);
            }
        }
    }
    let settings_json = match serde_json::to_string(&settings) {
        Ok(s) => s,
        Err(err) => {
            return (
                StatusCode::UNPROCESSABLE_ENTITY,
                Json(json!({ "error": format!("settings serialization: {err}") })),
            )
                .into_response()
        }
    };
    let now = chrono::Utc::now().to_rfc3339();
    let updated: Result<u64, sqlx::Error> = match &state.db {
        xpay_db::Database::Sqlite(pool) => sqlx::query(
            "UPDATE tenants SET name = ?, settings_json = ?, updated_at = ? WHERE id = ?",
        )
        .bind(&name)
        .bind(&settings_json)
        .bind(&now)
        .bind(&tenant_id)
        .execute(pool)
        .await
        .map(|r| r.rows_affected()),
        xpay_db::Database::Postgres(pool) => sqlx::query(
            "UPDATE tenants SET name = $1, settings_json = $2, updated_at = $3 WHERE id = $4",
        )
        .bind(&name)
        .bind(&settings_json)
        .bind(&now)
        .bind(&tenant_id)
        .execute(pool)
        .await
        .map(|r| r.rows_affected()),
    };
    match updated {
        Ok(1) => {}
        Ok(_) => {
            return (StatusCode::NOT_FOUND, Json(json!({ "error": "not found" }))).into_response()
        }
        Err(err) => return error_response(xpay_db::DbError::Sqlx(err)),
    }
    match state.db.get_tenant(&tenant_id).await {
        Ok(Some(t)) => {
            let mut body = tenant_json(&t, "");
            if let Value::Object(map) = &mut body {
                map.insert("settings".into(), settings_value(&t));
            }
            (StatusCode::OK, Json(body)).into_response()
        }
        _ => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "error": "reload failed" })),
        )
            .into_response(),
    }
}

// ---------------------------------------------------------------------------
// Members (14-04)
// ---------------------------------------------------------------------------

#[derive(Deserialize)]
pub struct AddMemberRequest {
    pub email: String,
    #[serde(default = "default_member_role")]
    pub role: String,
}

fn default_member_role() -> String {
    "member".into()
}

/// `POST /tenants/{id}/members` — owner/admin adds an existing active user
/// by e-mail (direct add; invite tokens wait on a delivery-channel decision).
async fn add_member_route(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(tenant_id): Path<String>,
    Json(body): Json<AddMemberRequest>,
) -> Response {
    let (uid, _role, _st, _tenant) = match authenticate(&state.db, &headers).await {
        Ok(v) => v,
        Err(err) => return error_response(err),
    };
    if let Err(resp) = require_admin(&state, &tenant_id, &uid).await {
        return resp;
    }
    let email = body.email.trim().to_lowercase();
    let target = match state.db.get_user_by_email(&email).await {
        Ok(Some(u)) => u,
        Ok(None) => {
            return (
                StatusCode::NOT_FOUND,
                Json(json!({ "error": "no active user with that email" })),
            )
                .into_response()
        }
        Err(err) => return error_response(err),
    };
    match state
        .db
        .add_member(&tenant_id, &target.id, &body.role)
        .await
    {
        Ok(m) => (
            StatusCode::CREATED,
            Json(json!({
                "tenant_id": m.tenant_id,
                "user_id": m.user_id,
                "email": target.email,
                "role": m.role,
                "status": m.status,
                "created_at": m.created_at,
            })),
        )
            .into_response(),
        Err(err) => error_response(err),
    }
}

/// `DELETE /tenants/{id}/members/{user_id}` — owner/admin removes a
/// membership; the last owner cannot be removed (409).
async fn remove_member_route(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((tenant_id, user_id)): Path<(String, String)>,
) -> Response {
    let (uid, _role, _st, _tenant) = match authenticate(&state.db, &headers).await {
        Ok(v) => v,
        Err(err) => return error_response(err),
    };
    if let Err(resp) = require_admin(&state, &tenant_id, &uid).await {
        return resp;
    }
    match state.db.remove_member(&tenant_id, &user_id).await {
        Ok(()) => (
            StatusCode::OK,
            Json(json!({ "tenant_id": tenant_id, "user_id": user_id, "removed": true })),
        )
            .into_response(),
        Err(err) => error_response(err),
    }
}

// ---------------------------------------------------------------------------
// Custom domains (14-03) — DNS TXT verification
// ---------------------------------------------------------------------------

/// Injectable TXT lookup so tests never touch the network and the system
/// resolver stays a one-file swap.
#[async_trait]
pub trait TxtResolver: Send + Sync {
    /// All TXT strings published at `name` (FQDN), or an error reason.
    async fn lookup_txt(&self, name: &str) -> Result<Vec<String>, String>;
}

/// Real DNS TXT lookup via hickory-resolver (system resolver config).
pub struct SystemTxtResolver {
    resolver: hickory_resolver::TokioResolver,
}

impl SystemTxtResolver {
    pub fn new() -> Result<Self, String> {
        let resolver = hickory_resolver::TokioResolver::builder_tokio()
            .map_err(|err| err.to_string())?
            .build();
        Ok(Self { resolver })
    }
}

#[async_trait]
impl TxtResolver for SystemTxtResolver {
    async fn lookup_txt(&self, name: &str) -> Result<Vec<String>, String> {
        let fqdn = if name.ends_with('.') {
            name.to_string()
        } else {
            format!("{name}.")
        };
        let response = self
            .resolver
            .txt_lookup(fqdn.as_str())
            .await
            .map_err(|err| err.to_string())?;
        let mut out = Vec::new();
        for record in response.iter() {
            let joined: String = record
                .txt_data()
                .iter()
                .map(|seg| String::from_utf8_lossy(seg).into_owned())
                .collect();
            out.push(joined);
        }
        Ok(out)
    }
}

/// Fallback when the system resolver cannot be constructed: every lookup
/// fails closed with the stored reason (domain verify stays honest).
pub struct UnavailableTxtResolver(pub String);

#[async_trait]
impl TxtResolver for UnavailableTxtResolver {
    async fn lookup_txt(&self, _name: &str) -> Result<Vec<String>, String> {
        Err(format!("TXT resolver unavailable: {}", self.0))
    }
}

fn valid_domain(domain: &str) -> bool {
    if domain.is_empty() || domain.len() > 253 || domain.contains(':') || domain.contains('/') {
        return false;
    }
    let labels: Vec<&str> = domain.split('.').collect();
    if labels.len() < 2 {
        return false;
    }
    labels.iter().all(|l| {
        !l.is_empty()
            && l.len() <= 63
            && l.chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
    }) && labels[labels.len() - 1]
        .chars()
        .all(|c| c.is_ascii_lowercase())
        && labels[labels.len() - 1].len() >= 2
}

fn txt_name_for(domain: &str) -> String {
    format!("_xpay-verify.{domain}")
}

fn txt_value_for(token: &str) -> String {
    format!("xpay-verify={token}")
}

fn domain_json(d: &xpay_db::TenantDomainRow) -> Value {
    json!({
        "domain": d.domain,
        "tenant_id": d.tenant_id,
        "verified": d.verified_at.is_some(),
        "verified_at": d.verified_at,
        "txt_name": txt_name_for(&d.domain),
        "expected_value": txt_value_for(&d.verification_token),
        "created_at": d.created_at,
    })
}

#[derive(Deserialize)]
pub struct CreateDomainRequest {
    pub domain: String,
}

/// `POST /tenants/{id}/domains` — owner/admin claims a domain and receives
/// the TXT record to publish. Globally unique claims → 409.
async fn create_domain(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(tenant_id): Path<String>,
    Json(body): Json<CreateDomainRequest>,
) -> Response {
    let (uid, _role, _st, _tenant) = match authenticate(&state.db, &headers).await {
        Ok(v) => v,
        Err(err) => return error_response(err),
    };
    if let Err(resp) = require_admin(&state, &tenant_id, &uid).await {
        return resp;
    }
    let domain = body.domain.trim().to_lowercase();
    if !valid_domain(&domain) {
        return (
            StatusCode::UNPROCESSABLE_ENTITY,
            Json(json!({ "error": "domain must be a lowercase DNS name like shop.example.com" })),
        )
            .into_response();
    }
    if let Ok(Some(existing)) = state.db.get_domain(&domain).await {
        if existing.tenant_id != tenant_id {
            return (
                StatusCode::CONFLICT,
                Json(json!({ "error": "domain already claimed" })),
            )
                .into_response();
        }
        // Same tenant re-claim: return the existing record (idempotent).
        return (StatusCode::OK, Json(domain_json(&existing))).into_response();
    }
    let token = uuid::Uuid::new_v4().simple().to_string();
    match state.db.create_domain(&tenant_id, &domain, &token).await {
        Ok(d) => (StatusCode::CREATED, Json(domain_json(&d))).into_response(),
        Err(err) => error_response(err),
    }
}

/// `GET /tenants/{id}/domains` — member-readable list.
async fn list_domains(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(tenant_id): Path<String>,
) -> Response {
    let (uid, _role, _st, _tenant) = match authenticate(&state.db, &headers).await {
        Ok(v) => v,
        Err(err) => return error_response(err),
    };
    if let Err(resp) = require_membership(&state, &tenant_id, &uid).await {
        return resp;
    }
    match state.db.list_domains(&tenant_id).await {
        Ok(rows) => {
            let domains: Vec<Value> = rows.iter().map(domain_json).collect();
            (StatusCode::OK, Json(json!({ "domains": domains }))).into_response()
        }
        Err(err) => error_response(err),
    }
}

/// `POST /tenants/{id}/domains/{domain}/verify` — owner/admin triggers a
/// real TXT lookup; a match stamps `verified_at` (idempotent).
async fn verify_domain(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((tenant_id, domain)): Path<(String, String)>,
) -> Response {
    let (uid, _role, _st, _tenant) = match authenticate(&state.db, &headers).await {
        Ok(v) => v,
        Err(err) => return error_response(err),
    };
    if let Err(resp) = require_admin(&state, &tenant_id, &uid).await {
        return resp;
    }
    let domain = domain.to_lowercase();
    let row = match state.db.get_domain(&domain).await {
        Ok(Some(d)) if d.tenant_id == tenant_id => d,
        Ok(_) => {
            return (StatusCode::NOT_FOUND, Json(json!({ "error": "not found" }))).into_response()
        }
        Err(err) => return error_response(err),
    };
    if row.verified_at.is_some() {
        return (
            StatusCode::OK,
            Json(json!({ "domain": domain, "verified": true })),
        )
            .into_response();
    }
    let name = txt_name_for(&domain);
    let expected = txt_value_for(&row.verification_token);
    match state.txt.lookup_txt(&name).await {
        Ok(records) => {
            if records.iter().any(|r| r.trim() == expected) {
                match state.db.mark_domain_verified(&tenant_id, &domain).await {
                    Ok(true) => (
                        StatusCode::OK,
                        Json(json!({ "domain": domain, "verified": true })),
                    )
                        .into_response(),
                    Ok(false) => (StatusCode::NOT_FOUND, Json(json!({ "error": "not found" })))
                        .into_response(),
                    Err(err) => error_response(err),
                }
            } else {
                (
                    StatusCode::CONFLICT,
                    Json(json!({
                        "domain": domain,
                        "verified": false,
                        "reason": "TXT record does not match",
                        "expected": { "name": name, "value": expected },
                        "observed": records,
                    })),
                )
                    .into_response()
            }
        }
        Err(reason) => (
            StatusCode::CONFLICT,
            Json(json!({
                "domain": domain,
                "verified": false,
                "reason": reason,
                "expected": { "name": name, "value": expected },
            })),
        )
            .into_response(),
    }
}

/// `DELETE /tenants/{id}/domains/{domain}` — owner/admin drops the claim.
async fn delete_domain_route(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((tenant_id, domain)): Path<(String, String)>,
) -> Response {
    let (uid, _role, _st, _tenant) = match authenticate(&state.db, &headers).await {
        Ok(v) => v,
        Err(err) => return error_response(err),
    };
    if let Err(resp) = require_admin(&state, &tenant_id, &uid).await {
        return resp;
    }
    match state
        .db
        .delete_domain(&tenant_id, &domain.to_lowercase())
        .await
    {
        Ok(true) => (
            StatusCode::OK,
            Json(json!({ "domain": domain, "deleted": true })),
        )
            .into_response(),
        Ok(false) => (StatusCode::NOT_FOUND, Json(json!({ "error": "not found" }))).into_response(),
        Err(err) => error_response(err),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn invite_email_body_carries_token_and_instructions() {
        let body = invite_email_body("t_abc123", "tok-42", None);
        assert!(body.contains("tok-42"), "{body}");
        assert!(body.contains("t_abc123"), "{body}");
        assert!(body.contains("POST /invites/accept"), "{body}");
        assert!(body.contains("7 days"), "{body}");
        assert!(!body.contains("token_hash"), "{body}");
    }

    #[test]
    fn invite_email_body_with_base_url_links_to_accept() {
        let body = invite_email_body("t_abc123", "tok-42", Some("https://app.example.com"));
        assert!(
            body.contains("https://app.example.com/invites/accept?token=tok-42"),
            "{body}"
        );
    }

    #[test]
    fn email_notifier_without_env_is_none() {
        // The test process never sets XPAY_SMTP_HOST (contract tests run in
        // other processes; this crate's unit tests do not set it either).
        // Guard against a developer environment leaking in: only assert the
        // happy property when the variable is genuinely absent.
        if std::env::var("XPAY_SMTP_HOST").is_err() {
            assert!(EmailNotifier::from_env().is_none());
        }
    }
}
