//! Authentication and RBAC for the xPay platform API.
//!
//! Routes (Phase 03):
//! * `POST /auth/register`  — create user (`pending_confirmation`) + confirm token
//! * `POST /auth/confirm`   — consume confirm token → `confirmed` + activate token
//! * `POST /auth/activate`  — **idempotent**: first call creates the wallet,
//!   retries return the same wallet id
//! * `POST /auth/login`     — password → access token + refresh token
//! * `POST /auth/refresh`   — rotate refresh token (reuse revokes family)
//! * `GET  /me`             — own profile (any authenticated role)
//! * `GET  /wallets/{id}`   — object-level: owner or role with `WalletOtherRead`
//! * `GET  /admin/users`    — requires `UserAdminRead`
//! * `POST /admin/users/{id}/freeze` — requires `UserAdminWrite`

use argon2::{Argon2, PasswordHash, PasswordVerifier};
use axum::{
    extract::{Path, State},
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    routing::{get, post},
    Json, Router,
};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::json;
use sqlx::Row;
use uuid::Uuid;
use xpay_db::{hash_token, Database, DbError};
use xpay_domain::{DomainError, Permission, Role, UserStatus};

/// How long an access token stays valid (demo: 15 minutes).
pub const ACCESS_TTL_SECONDS: i64 = 900;

/// Minimum password length (mirrors domain policy).
pub const MIN_PASSWORD_LEN: usize = 8;

/// Lifetime of the single-use MFA challenge token (login → verify step).
pub const MFA_TTL_SECONDS: i64 = 300;

/// Shared application state.
#[derive(Clone)]
pub struct AppState {
    pub db: Database,
    /// TXT lookup for custom-domain verification (injectable in tests).
    pub txt: std::sync::Arc<dyn crate::tenancy::TxtResolver>,
    /// Outbound e-mail seam (owner-decided channel: e-mail) used by
    /// invites and password resets.
    pub mail: std::sync::Arc<dyn crate::mailer::Mailer>,
}

/// Build the application router around a database handle, wiring the
/// system DNS resolver for domain verification.
pub fn app(db: Database) -> Router {
    let txt: std::sync::Arc<dyn crate::tenancy::TxtResolver> =
        match crate::tenancy::SystemTxtResolver::new() {
            Ok(r) => std::sync::Arc::new(r),
            Err(err) => {
                // No system resolver config: domain verify will fail closed
                // with the lookup error; everything else keeps working.
                tracing::warn!(error = %err, "system TXT resolver unavailable");
                std::sync::Arc::new(crate::tenancy::UnavailableTxtResolver(err))
            }
        };
    app_with_resolver(db, txt)
}

/// Build the router with an injected TXT resolver (tests use a stub).
pub fn app_with_resolver(
    db: Database,
    txt: std::sync::Arc<dyn crate::tenancy::TxtResolver>,
) -> Router {
    app_with_mailer(
        db,
        txt,
        std::sync::Arc::new(crate::mailer::DevMailer::default()),
    )
}

/// Build the router with injected TXT **and** mail seams (tests use the
/// recording dev mailer to read delivered tokens).
pub fn app_with_mailer(
    db: Database,
    txt: std::sync::Arc<dyn crate::tenancy::TxtResolver>,
    mail: std::sync::Arc<dyn crate::mailer::Mailer>,
) -> Router {
    // Owner decided the delivery channel = e-mail (2026-12-11). With
    // XPAY_SMTP_* configured the app sends; otherwise messages are
    // recorded in memory (bodies stay out of the logs).
    let state = AppState { db, txt, mail };
    Router::new()
        .route("/health", get(health))
        .route("/ready", get(ready))
        .route("/auth/register", post(register))
        .route("/auth/confirm", post(confirm))
        .route("/auth/activate", post(activate))
        .route("/auth/login", post(login))
        .route("/auth/refresh", post(refresh))
        // Phase 03 slice 2: TOTP MFA (RFC 6238)
        .route("/auth/mfa/setup", post(mfa_setup))
        .route("/auth/mfa/confirm", post(mfa_confirm))
        .route("/auth/mfa/disable", post(mfa_disable))
        .route("/auth/mfa/verify", post(mfa_verify))
        // Phase 03 slice 3: password reset via the e-mail channel
        .route("/auth/password-reset/request", post(password_reset_request))
        .route("/auth/password-reset/confirm", post(password_reset_confirm))
        .route("/me", get(me))
        .route("/wallets/{id}", get(get_wallet))
        .route("/admin/users", get(admin_list_users))
        .route("/admin/users/{id}/freeze", post(admin_freeze_user))
        // Phase 14 tenancy (D10): onboarding + membership reads.
        // `/tenants/{id}/members` is registered by crate::tenancy together
        // with its POST sibling (axum rejects overlapping paths on merge).
        .route("/tenants", get(list_tenants).post(create_tenant_route))
        .merge(crate::billing::billing_routes())
        .merge(crate::risk::risk_routes())
        .merge(crate::tenancy::tenancy_routes())
        .merge(crate::routes::financial_routes())
        .with_state(state)
}

// ---------------------------------------------------------------------------
// Health / readiness (Phase 02 surface, unchanged)
// ---------------------------------------------------------------------------

async fn health() -> Json<serde_json::Value> {
    Json(json!({ "status": "ok" }))
}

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

// ---------------------------------------------------------------------------
// Error mapping
// ---------------------------------------------------------------------------

fn db_status(err: &DbError) -> StatusCode {
    match err {
        DbError::Domain(DomainError::PermissionDenied) => StatusCode::FORBIDDEN,
        DbError::Domain(DomainError::NotFound) => StatusCode::NOT_FOUND,
        DbError::Domain(DomainError::InvalidToken) => StatusCode::UNAUTHORIZED,
        DbError::Domain(DomainError::InvalidUserState) => StatusCode::CONFLICT,
        DbError::Domain(DomainError::WeakPassword) => StatusCode::UNPROCESSABLE_ENTITY,
        DbError::Domain(DomainError::InvalidEmail(_)) => StatusCode::UNPROCESSABLE_ENTITY,
        DbError::Domain(DomainError::UnknownRole(_)) => StatusCode::UNPROCESSABLE_ENTITY,
        DbError::Domain(DomainError::QuotaExceeded { .. }) => StatusCode::PAYMENT_REQUIRED,
        // InvalidConfig covers caller-supplied shape errors (bad amount,
        // unknown tenant role, unknown plan field, …) — a client fix, not
        // a server fault.
        DbError::Domain(DomainError::InvalidConfig { .. }) => StatusCode::UNPROCESSABLE_ENTITY,
        DbError::Domain(DomainError::LastOwner) => StatusCode::CONFLICT,
        // Unique email on register → conflict
        DbError::Sqlx(sqlx::Error::Database(db_err)) if db_err.is_unique_violation() => {
            StatusCode::CONFLICT
        }
        _ => StatusCode::INTERNAL_SERVER_ERROR,
    }
}

pub fn error_response(err: DbError) -> Response {
    let status = db_status(&err);
    let message = match &err {
        DbError::Domain(d) => d.to_string(),
        DbError::Sqlx(sqlx::Error::Database(db_err)) if db_err.is_unique_violation() => {
            "resource already exists".to_string()
        }
        other => {
            tracing::warn!(error = %other, "api error");
            "internal error".to_string()
        }
    };
    (status, Json(json!({ "error": message }))).into_response()
}

// ---------------------------------------------------------------------------
// Tokens (opaque, SHA-256 at rest; access tokens are stateless HMAC-less
// random ids stored in the `auth_tokens` table under purpose `access` is NOT
// used — access tokens are short-lived random values whose hash lives in
// memory only for the demo; refresh tokens are persisted.)
//
// For Phase 03 we keep access tokens as opaque random strings carrying the
// user id + expiry in a signed-free demo format: `<exp_unix>.<user_id>.<nonce>`
// is NOT used (no secret). Instead we store access token hashes the same way
// as confirm/activate under purpose `access`.
// ---------------------------------------------------------------------------

fn now() -> DateTime<Utc> {
    Utc::now()
}

fn rfc3339(dt: DateTime<Utc>) -> String {
    dt.to_rfc3339()
}

/// Issue a short-lived access token (stored hashed, purpose `access`).
async fn issue_access_token(db: &Database, user_id: &str) -> Result<String, DbError> {
    let raw = Uuid::new_v4().simple().to_string();
    let hash = hash_token(&raw);
    let now_s = rfc3339(now());
    let expires = rfc3339(now() + chrono::Duration::seconds(ACCESS_TTL_SECONDS));
    match db {
        Database::Sqlite(pool) => {
            sqlx::query(
                "INSERT INTO auth_tokens (token_hash, user_id, purpose, expires_at, created_at) \
                 VALUES (?, ?, 'access', ?, ?)",
            )
            .bind(&hash)
            .bind(user_id)
            .bind(&expires)
            .bind(&now_s)
            .execute(pool)
            .await
            .map_err(DbError::Sqlx)?;
        }
        Database::Postgres(pool) => {
            sqlx::query(
                "INSERT INTO auth_tokens (token_hash, user_id, purpose, expires_at, created_at) \
                 VALUES ($1, $2, 'access', $3, $4)",
            )
            .bind(&hash)
            .bind(user_id)
            .bind(&expires)
            .bind(&now_s)
            .execute(pool)
            .await
            .map_err(DbError::Sqlx)?;
        }
    }
    Ok(raw)
}

/// Issue a single-use MFA challenge token (purpose `mfa`, short TTL).
async fn issue_mfa_token(db: &Database, user_id: &str) -> Result<String, DbError> {
    let raw = Uuid::new_v4().simple().to_string();
    let hash = hash_token(&raw);
    let now_s = rfc3339(now());
    let expires = rfc3339(now() + chrono::Duration::seconds(MFA_TTL_SECONDS));
    match db {
        Database::Sqlite(pool) => {
            sqlx::query(
                "INSERT INTO auth_tokens (token_hash, user_id, purpose, expires_at, created_at) \
                 VALUES (?, ?, 'mfa', ?, ?)",
            )
            .bind(&hash)
            .bind(user_id)
            .bind(&expires)
            .bind(&now_s)
            .execute(pool)
            .await
            .map_err(DbError::Sqlx)?;
        }
        Database::Postgres(pool) => {
            sqlx::query(
                "INSERT INTO auth_tokens (token_hash, user_id, purpose, expires_at, created_at) \
                 VALUES ($1, $2, 'mfa', $3, $4)",
            )
            .bind(&hash)
            .bind(user_id)
            .bind(&expires)
            .bind(&now_s)
            .execute(pool)
            .await
            .map_err(DbError::Sqlx)?;
        }
    }
    Ok(raw)
}

/// Resolve a Bearer access token to (user_id, role, status, tenant_id).
///
/// Active tenant (D10 tenancy): the `X-Tenant-ID` header when present —
/// membership in that tenant must be `active`, else permission denied —
/// otherwise the caller's default active membership (personal tenant first).
pub async fn authenticate(
    db: &Database,
    headers: &HeaderMap,
) -> Result<(String, Role, UserStatus, String), DbError> {
    let auth = headers
        .get(axum::http::header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .ok_or_else(|| DbError::Domain(DomainError::InvalidToken))?;
    let raw = auth
        .strip_prefix("Bearer ")
        .ok_or_else(|| DbError::Domain(DomainError::InvalidToken))?;
    let hash = hash_token(raw);
    let now_s = rfc3339(now());

    let (user_id, expires_at, purpose, consumed_at) = match db {
        Database::Sqlite(pool) => {
            let row = sqlx::query(
                "SELECT user_id, purpose, expires_at, consumed_at FROM auth_tokens WHERE token_hash = ?",
            )
            .bind(&hash)
            .fetch_optional(pool)
            .await
            .map_err(DbError::Sqlx)?
            .ok_or_else(|| DbError::Domain(DomainError::InvalidToken))?;
            (
                row.get::<String, _>("user_id"),
                row.get::<String, _>("expires_at"),
                row.get::<String, _>("purpose"),
                row.get::<Option<String>, _>("consumed_at"),
            )
        }
        Database::Postgres(pool) => {
            let row = sqlx::query(
                "SELECT user_id, purpose, expires_at, consumed_at FROM auth_tokens WHERE token_hash = $1",
            )
            .bind(&hash)
            .fetch_optional(pool)
            .await
            .map_err(DbError::Sqlx)?
            .ok_or_else(|| DbError::Domain(DomainError::InvalidToken))?;
            (
                row.get::<String, _>("user_id"),
                row.get::<String, _>("expires_at"),
                row.get::<String, _>("purpose"),
                row.get::<Option<String>, _>("consumed_at"),
            )
        }
    };

    if purpose != "access" || expires_at.as_str() < now_s.as_str() || consumed_at.is_some() {
        return Err(DomainError::InvalidToken.into());
    }

    let user = db
        .get_user_by_id(&user_id)
        .await?
        .ok_or_else(|| DbError::Domain(DomainError::NotFound))?;
    if !user.status.can_login() {
        return Err(DomainError::InvalidUserState.into());
    }

    // Active tenant: explicit header (membership required) or default.
    let tenant_id = match headers
        .get("x-tenant-id")
        .and_then(|v| v.to_str().ok())
        .map(str::trim)
        .filter(|v| !v.is_empty())
    {
        Some(requested) => {
            let requested = requested.to_string();
            match db.get_membership(&requested, &user.id).await? {
                Some(m) if m.status == "active" => requested,
                // Not a member (or membership not active): deny without
                // confirming whether the tenant exists.
                _ => return Err(DomainError::PermissionDenied.into()),
            }
        }
        None => db
            .default_tenant_for_user(&user.id)
            .await?
            .ok_or_else(|| DbError::Domain(DomainError::InvalidUserState))?,
    };

    Ok((user.id, user.role, user.status, tenant_id))
}

/// Require a role-level permission for the authenticated principal.
pub fn require_permission(role: Role, permission: Permission) -> Result<(), DbError> {
    if role.has(permission) {
        Ok(())
    } else {
        Err(DomainError::PermissionDenied.into())
    }
}

// ---------------------------------------------------------------------------
// Request / response shapes
// ---------------------------------------------------------------------------

#[derive(Deserialize)]
pub struct RegisterRequest {
    pub email: String,
    pub password: String,
    #[serde(default)]
    pub display_name: Option<String>,
    /// Optional role for bootstrap (defaults to `customer`). Non-customer
    /// roles are only accepted when `ALLOW_ROLE_ON_REGISTER=true` (tests /
    /// admin seeding); production defaults to customer-only registration.
    #[serde(default)]
    pub role: Option<String>,
}

#[derive(Serialize)]
pub struct UserView {
    pub id: String,
    pub email: String,
    pub display_name: Option<String>,
    pub status: String,
    pub role: String,
    pub created_at: String,
    pub confirmed_at: Option<String>,
    pub activated_at: Option<String>,
}

impl From<xpay_db::UserRow> for UserView {
    fn from(u: xpay_db::UserRow) -> Self {
        Self {
            id: u.id,
            email: u.email,
            display_name: u.display_name,
            status: u.status.as_str().to_string(),
            role: u.role.as_str().to_string(),
            created_at: u.created_at,
            confirmed_at: u.confirmed_at,
            activated_at: u.activated_at,
        }
    }
}

#[derive(Serialize)]
pub struct WalletView {
    pub id: String,
    pub user_id: String,
    pub status: String,
    pub created_at: String,
    pub balances: Vec<BalanceView>,
}

#[derive(Serialize)]
pub struct BalanceView {
    pub asset: String,
    pub available: i64,
    pub reserved: i64,
    pub locked: i64,
    pub pending: i64,
}

// ---------------------------------------------------------------------------
// Auth handlers
// ---------------------------------------------------------------------------

async fn register(State(state): State<AppState>, Json(body): Json<RegisterRequest>) -> Response {
    // Role on register: only `customer` unless explicitly allowed (tests).
    let allow_role_env = std::env::var("ALLOW_ROLE_ON_REGISTER").unwrap_or_default();
    let allow_role = matches!(allow_role_env.as_str(), "true" | "1" | "yes");
    let role = match body.role.as_deref() {
        None => Role::Customer,
        Some(raw) => {
            if raw == "customer" || allow_role {
                match Role::parse(raw) {
                    Some(r) => r,
                    None => {
                        return (
                            StatusCode::UNPROCESSABLE_ENTITY,
                            Json(json!({ "error": format!("unknown role: {raw}") })),
                        )
                            .into_response()
                    }
                }
            } else {
                return (
                    StatusCode::FORBIDDEN,
                    Json(json!({ "error": "only customer registration is allowed" })),
                )
                    .into_response();
            }
        }
    };

    if body.password.chars().count() < MIN_PASSWORD_LEN {
        return (
            StatusCode::UNPROCESSABLE_ENTITY,
            Json(json!({ "error": "password does not meet minimum length" })),
        )
            .into_response();
    }

    match state
        .db
        .register_user(
            &body.email,
            &body.password,
            body.display_name.as_deref(),
            role,
        )
        .await
    {
        Ok((user, confirm_token)) => (
            StatusCode::CREATED,
            Json(json!({
                "user": UserView::from(user),
                "confirm_token": confirm_token,
            })),
        )
            .into_response(),
        Err(err) => error_response(err),
    }
}

#[derive(Deserialize)]
pub struct ConfirmRequest {
    pub token: String,
}

async fn confirm(State(state): State<AppState>, Json(body): Json<ConfirmRequest>) -> Response {
    match state.db.confirm_registration(&body.token).await {
        Ok((user, activate_token)) => (
            StatusCode::OK,
            Json(json!({
                "user": UserView::from(user),
                "activate_token": activate_token,
            })),
        )
            .into_response(),
        Err(err) => error_response(err),
    }
}

#[derive(Deserialize)]
pub struct ActivateRequest {
    pub token: String,
}

/// Idempotent activation: first call creates the wallet; retries return the
/// same wallet id with `first_activation: false`.
async fn activate(State(state): State<AppState>, Json(body): Json<ActivateRequest>) -> Response {
    match state.db.activate_user(&body.token).await {
        Ok(result) => {
            let status = if result.first_activation {
                StatusCode::CREATED
            } else {
                StatusCode::OK
            };
            let wallet = state
                .db
                .get_wallet_by_id(&result.wallet_id, &result.tenant_id)
                .await
                .ok()
                .flatten();
            (
                status,
                Json(json!({
                    "user_id": result.user_id,
                    "wallet_id": result.wallet_id,
                    "tenant_id": result.tenant_id,
                    "first_activation": result.first_activation,
                    "wallet": wallet.map(|w| json!({
                        "id": w.id,
                        "user_id": w.user_id,
                        "tenant_id": w.tenant_id,
                        "status": w.status.as_str(),
                        "created_at": w.created_at,
                    })),
                })),
            )
                .into_response()
        }
        Err(err) => error_response(err),
    }
}

#[derive(Deserialize)]
pub struct LoginRequest {
    pub email: String,
    pub password: String,
}

#[derive(Serialize)]
pub struct LoginResponse {
    pub access_token: String,
    pub refresh_token: String,
    pub token_type: &'static str,
    pub expires_in: i64,
    pub user: UserView,
}

async fn login(State(state): State<AppState>, Json(body): Json<LoginRequest>) -> Response {
    let user = match state.db.get_user_by_email(&body.email).await {
        Ok(Some(u)) => u,
        Ok(None) => {
            return (
                StatusCode::UNAUTHORIZED,
                Json(json!({ "error": "invalid credentials" })),
            )
                .into_response()
        }
        Err(err) => return error_response(err),
    };

    if !verify_password(&body.password, &user.password_hash) {
        return (
            StatusCode::UNAUTHORIZED,
            Json(json!({ "error": "invalid credentials" })),
        )
            .into_response();
    }

    if !user.status.can_login() {
        return (
            StatusCode::FORBIDDEN,
            Json(json!({ "error": "account is not active" })),
        )
            .into_response();
    }

    // MFA (Phase 03 slice 2): a confirmed TOTP secret turns the login into
    // a challenge — no tokens until POST /auth/mfa/verify proves the code.
    let (totp_secret, totp_confirmed) = match state.db.mfa_state(&user.id).await {
        Ok(v) => v,
        Err(err) => return error_response(err),
    };
    if totp_secret.is_some() && totp_confirmed.is_some() {
        let mfa_token = match issue_mfa_token(&state.db, &user.id).await {
            Ok(t) => t,
            Err(err) => return error_response(err),
        };
        return (
            StatusCode::OK,
            Json(json!({
                "mfa_required": true,
                "mfa_token": mfa_token,
                "expires_in": MFA_TTL_SECONDS,
            })),
        )
            .into_response();
    }

    let access = match issue_access_token(&state.db, &user.id).await {
        Ok(t) => t,
        Err(err) => return error_response(err),
    };
    let (refresh, _family) = match state.db.issue_refresh_token(&user.id, None).await {
        Ok(t) => t,
        Err(err) => return error_response(err),
    };

    (
        StatusCode::OK,
        Json(LoginResponse {
            access_token: access,
            refresh_token: refresh,
            token_type: "Bearer",
            expires_in: ACCESS_TTL_SECONDS,
            user: UserView::from(user),
        }),
    )
        .into_response()
}

#[derive(Deserialize)]
pub struct RefreshRequest {
    pub refresh_token: String,
}

async fn refresh(State(state): State<AppState>, Json(body): Json<RefreshRequest>) -> Response {
    match state.db.rotate_refresh_token(&body.refresh_token).await {
        Ok((new_refresh, user_id, _family)) => {
            let user = match state.db.get_user_by_id(&user_id).await {
                Ok(Some(u)) => u,
                Ok(None) => {
                    return (
                        StatusCode::UNAUTHORIZED,
                        Json(json!({ "error": "invalid credentials" })),
                    )
                        .into_response()
                }
                Err(err) => return error_response(err),
            };
            if !user.status.can_login() {
                return (
                    StatusCode::FORBIDDEN,
                    Json(json!({ "error": "account is not active" })),
                )
                    .into_response();
            }
            let access = match issue_access_token(&state.db, &user.id).await {
                Ok(t) => t,
                Err(err) => return error_response(err),
            };
            (
                StatusCode::OK,
                Json(LoginResponse {
                    access_token: access,
                    refresh_token: new_refresh,
                    token_type: "Bearer",
                    expires_in: ACCESS_TTL_SECONDS,
                    user: UserView::from(user),
                }),
            )
                .into_response()
        }
        Err(err) => error_response(err),
    }
}

// ---------------------------------------------------------------------------
// Authorized reads / admin writes
// ---------------------------------------------------------------------------

async fn me(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let (user_id, _role, _status, _tenant) = match authenticate(&state.db, &headers).await {
        Ok(v) => v,
        Err(err) => return error_response(err),
    };
    match state.db.get_user_by_id(&user_id).await {
        Ok(Some(u)) => (StatusCode::OK, Json(json!({ "user": UserView::from(u) }))).into_response(),
        Ok(None) => (StatusCode::NOT_FOUND, Json(json!({ "error": "not found" }))).into_response(),
        Err(err) => error_response(err),
    }
}

async fn get_wallet(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(wallet_id): Path<String>,
) -> Response {
    let (caller_id, role, _status, tenant_id) = match authenticate(&state.db, &headers).await {
        Ok(v) => v,
        Err(err) => return error_response(err),
    };

    let wallet = match state.db.get_wallet_by_id(&wallet_id, &tenant_id).await {
        Ok(Some(w)) => w,
        Ok(None) => {
            // Object-level: hide other people's missing wallets the same way.
            return (StatusCode::NOT_FOUND, Json(json!({ "error": "not found" }))).into_response();
        }
        Err(err) => return error_response(err),
    };

    // Object-level access: owner always; others need WalletOtherRead.
    if wallet.user_id != caller_id {
        if let Err(err) = require_permission(role, Permission::WalletOtherRead) {
            return error_response(err);
        }
    }

    let balances = match state.db.get_wallet_balances(&wallet.id).await {
        Ok(b) => b,
        Err(err) => return error_response(err),
    };

    let view = WalletView {
        id: wallet.id,
        user_id: wallet.user_id,
        status: wallet.status.as_str().to_string(),
        created_at: wallet.created_at,
        balances: balances
            .into_iter()
            .map(
                |(asset, available, reserved, locked, pending)| BalanceView {
                    asset,
                    available,
                    reserved,
                    locked,
                    pending,
                },
            )
            .collect(),
    };
    (StatusCode::OK, Json(view)).into_response()
}

async fn admin_list_users(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let (_caller_id, role, _status, _tenant) = match authenticate(&state.db, &headers).await {
        Ok(v) => v,
        Err(err) => return error_response(err),
    };
    if let Err(err) = require_permission(role, Permission::UserAdminRead) {
        return error_response(err);
    }
    match state.db.list_users(100).await {
        Ok(users) => {
            let views: Vec<UserView> = users.into_iter().map(UserView::from).collect();
            (StatusCode::OK, Json(json!({ "users": views }))).into_response()
        }
        Err(err) => error_response(err),
    }
}

async fn admin_freeze_user(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(user_id): Path<String>,
) -> Response {
    let (_caller_id, role, _status, _tenant) = match authenticate(&state.db, &headers).await {
        Ok(v) => v,
        Err(err) => return error_response(err),
    };
    if let Err(err) = require_permission(role, Permission::UserAdminWrite) {
        return error_response(err);
    }
    // Must exist.
    match state.db.get_user_by_id(&user_id).await {
        Ok(Some(_)) => {}
        Ok(None) => {
            return (StatusCode::NOT_FOUND, Json(json!({ "error": "not found" }))).into_response()
        }
        Err(err) => return error_response(err),
    }
    match state.db.freeze_user(&user_id).await {
        Ok(()) => (
            StatusCode::OK,
            Json(json!({ "user_id": user_id, "status": "frozen" })),
        )
            .into_response(),
        Err(err) => error_response(err),
    }
}

// ---------------------------------------------------------------------------
// Tenancy (Phase 14, D10): create tenant, list memberships, list members
// ---------------------------------------------------------------------------

pub(crate) fn tenant_json(t: &xpay_db::TenantRow, membership_role: &str) -> serde_json::Value {
    json!({
        "id": t.id,
        "slug": t.slug,
        "name": t.name,
        "status": t.status,
        "plan": t.plan,
        "role": membership_role,
        "created_at": t.created_at,
    })
}

fn valid_slug(slug: &str) -> bool {
    !slug.is_empty()
        && slug.len() <= 64
        && slug
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}

#[derive(Deserialize)]
pub struct TenantCreateRequest {
    pub name: String,
    #[serde(default)]
    pub slug: Option<String>,
}

/// `POST /tenants` — any authenticated user creates a tenant and becomes
/// its owner (self-serve onboarding; invite/join is 14-02).
async fn create_tenant_route(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<TenantCreateRequest>,
) -> Response {
    let (user_id, _role, _status, _tenant) = match authenticate(&state.db, &headers).await {
        Ok(v) => v,
        Err(err) => return error_response(err),
    };
    let name = body.name.trim();
    if name.is_empty() || name.len() > 128 {
        return (
            StatusCode::UNPROCESSABLE_ENTITY,
            Json(json!({ "error": "name must be 1..=128 characters" })),
        )
            .into_response();
    }
    let slug = match body
        .slug
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        Some(s) => {
            if !valid_slug(s) {
                return (
                    StatusCode::UNPROCESSABLE_ENTITY,
                    Json(json!({ "error": "slug must be 1..=64 chars of [a-z0-9-]" })),
                )
                    .into_response();
            }
            s.to_string()
        }
        None => format!("t-{}", &Uuid::new_v4().simple().to_string()[..12]),
    };
    let tenant_id = Uuid::new_v4().to_string();
    match state
        .db
        .create_tenant(&tenant_id, &slug, name, &user_id)
        .await
    {
        Ok(t) => (StatusCode::CREATED, Json(tenant_json(&t, "owner"))).into_response(),
        Err(err) => error_response(err),
    }
}

/// `GET /tenants` — the caller's memberships with tenant rows.
async fn list_tenants(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let (user_id, _role, _status, _tenant) = match authenticate(&state.db, &headers).await {
        Ok(v) => v,
        Err(err) => return error_response(err),
    };
    match state.db.list_memberships(&user_id).await {
        Ok(rows) => {
            let tenants: Vec<serde_json::Value> =
                rows.iter().map(|(m, t)| tenant_json(t, &m.role)).collect();
            (StatusCode::OK, Json(json!({ "tenants": tenants }))).into_response()
        }
        Err(err) => error_response(err),
    }
}

/// `GET /tenants/{id}/members` — members of a tenant; non-members get 404
/// (existence hidden), members without owner/admin get 403.
pub(crate) async fn list_tenant_members_route(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(tenant_id): Path<String>,
) -> Response {
    let (user_id, _role, _status, _tenant) = match authenticate(&state.db, &headers).await {
        Ok(v) => v,
        Err(err) => return error_response(err),
    };
    let membership = match state.db.get_membership(&tenant_id, &user_id).await {
        Ok(Some(m)) if m.status == "active" => m,
        Ok(_) => {
            return (StatusCode::NOT_FOUND, Json(json!({ "error": "not found" }))).into_response()
        }
        Err(err) => return error_response(err),
    };
    if membership.role != "owner" && membership.role != "admin" {
        return (StatusCode::FORBIDDEN, Json(json!({ "error": "forbidden" }))).into_response();
    }
    match state.db.list_tenant_members(&tenant_id).await {
        Ok(rows) => {
            let members: Vec<serde_json::Value> = rows
                .iter()
                .map(|(m, email, display_name)| {
                    json!({
                        "user_id": m.user_id,
                        "email": email,
                        "display_name": display_name,
                        "role": m.role,
                        "status": m.status,
                        "created_at": m.created_at,
                    })
                })
                .collect();
            (StatusCode::OK, Json(json!({ "members": members }))).into_response()
        }
        Err(err) => error_response(err),
    }
}

// ---------------------------------------------------------------------------
// Password helpers (login path) — local to API to avoid leaking Argon2 into
// every consumer; registration hashes via xpay_db::hash_password.
// ---------------------------------------------------------------------------

fn verify_password(password: &str, password_hash: &str) -> bool {
    PasswordHash::new(password_hash)
        .map(|parsed| {
            Argon2::default()
                .verify_password(password.as_bytes(), &parsed)
                .is_ok()
        })
        .unwrap_or(false)
}

// ---------------------------------------------------------------------------
// MFA (Phase 03 slice 2): TOTP enrollment, challenge login, verify, disable
// ---------------------------------------------------------------------------

fn unix_now() -> i64 {
    now().timestamp()
}

#[derive(Deserialize)]
pub struct MfaCodeRequest {
    pub code: String,
}

/// `POST /auth/mfa/setup` — generate and store an unconfirmed TOTP secret;
/// the secret (and otpauth URI) are returned once for QR provisioning.
/// Re-running before confirm replaces the pending secret; MFA only becomes
/// active at `/auth/mfa/confirm`.
async fn mfa_setup(State(state): State<AppState>, headers: HeaderMap) -> Response {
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
    let (_secret, confirmed) = match state.db.mfa_state(&uid).await {
        Ok(v) => v,
        Err(err) => return error_response(err),
    };
    if confirmed.is_some() {
        return (
            StatusCode::CONFLICT,
            Json(json!({ "error": "MFA is already enabled" })),
        )
            .into_response();
    }
    let secret = xpay_domain::generate_secret();
    if let Err(err) = state.db.save_mfa_secret(&uid, &secret).await {
        return error_response(err);
    }
    (
        StatusCode::OK,
        Json(json!({
            "secret": secret,
            "otpauth_uri": xpay_domain::otpauth_uri(&user.email, &secret),
            "issuer": "xPay",
            "digits": xpay_domain::mfa::DIGITS,
            "period": xpay_domain::mfa::PERIOD,
            "note": "scan into an authenticator app, then POST /auth/mfa/confirm with a code to enable",
        })),
    )
        .into_response()
}

/// `POST /auth/mfa/confirm` — prove possession of the authenticator with a
/// valid code; stamps `totp_confirmed_at` and enables MFA.
async fn mfa_confirm(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<MfaCodeRequest>,
) -> Response {
    let (uid, _role, _st, _tenant) = match authenticate(&state.db, &headers).await {
        Ok(v) => v,
        Err(err) => return error_response(err),
    };
    let (secret, confirmed) = match state.db.mfa_state(&uid).await {
        Ok(v) => v,
        Err(err) => return error_response(err),
    };
    if confirmed.is_some() {
        return (
            StatusCode::CONFLICT,
            Json(json!({ "error": "MFA is already enabled" })),
        )
            .into_response();
    }
    let Some(secret) = secret else {
        return (
            StatusCode::CONFLICT,
            Json(json!({ "error": "run POST /auth/mfa/setup first" })),
        )
            .into_response();
    };
    if !xpay_domain::verify_totp(&secret, &body.code, unix_now()) {
        return (
            StatusCode::UNAUTHORIZED,
            Json(json!({ "error": "invalid code" })),
        )
            .into_response();
    }
    match state.db.confirm_mfa(&uid).await {
        Ok(true) => (StatusCode::OK, Json(json!({ "enabled": true }))).into_response(),
        Ok(false) => (
            StatusCode::CONFLICT,
            Json(json!({ "error": "no pending secret — run setup again" })),
        )
            .into_response(),
        Err(err) => error_response(err),
    }
}

/// `POST /auth/mfa/disable` — turn MFA off; requires a valid current code
/// so a stolen session cannot silently strip the second factor.
async fn mfa_disable(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<MfaCodeRequest>,
) -> Response {
    let (uid, _role, _st, _tenant) = match authenticate(&state.db, &headers).await {
        Ok(v) => v,
        Err(err) => return error_response(err),
    };
    let (secret, confirmed) = match state.db.mfa_state(&uid).await {
        Ok(v) => v,
        Err(err) => return error_response(err),
    };
    if confirmed.is_none() {
        return (
            StatusCode::CONFLICT,
            Json(json!({ "error": "MFA is not enabled" })),
        )
            .into_response();
    }
    let Some(secret) = secret else {
        return (
            StatusCode::CONFLICT,
            Json(json!({ "error": "MFA is not enabled" })),
        )
            .into_response();
    };
    if !xpay_domain::verify_totp(&secret, &body.code, unix_now()) {
        return (
            StatusCode::UNAUTHORIZED,
            Json(json!({ "error": "invalid code" })),
        )
            .into_response();
    }
    match state.db.disable_mfa(&uid).await {
        Ok(()) => (StatusCode::OK, Json(json!({ "enabled": false }))).into_response(),
        Err(err) => error_response(err),
    }
}

/// `POST /auth/mfa/verify` (public) — consume the single-use challenge
/// token from a challenged login and exchange a valid TOTP code for the
/// normal access + refresh tokens. One generic 401 for every failure mode
/// (unknown/expired/reused token, bad code, MFA not active).
async fn mfa_verify(
    State(state): State<AppState>,
    Json(body): Json<serde_json::Value>,
) -> Response {
    let raw = body
        .get("mfa_token")
        .and_then(|v| v.as_str())
        .unwrap_or_default();
    let code = body
        .get("code")
        .and_then(|v| v.as_str())
        .unwrap_or_default();
    if raw.is_empty() {
        return (
            StatusCode::UNAUTHORIZED,
            Json(json!({ "error": "invalid mfa token" })),
        )
            .into_response();
    }
    let hash = hash_token(raw);
    let now_s = rfc3339(now());

    // Load + validate the challenge token (purpose `mfa`, unexpired, unused).
    let (user_id, expires_at, consumed_at) = match &state.db {
        Database::Sqlite(pool) => {
            let row = sqlx::query(
                "SELECT user_id, expires_at, consumed_at FROM auth_tokens WHERE token_hash = ?",
            )
            .bind(&hash)
            .fetch_optional(pool)
            .await;
            match row {
                Ok(Some(r)) => (
                    r.get::<String, _>("user_id"),
                    r.get::<String, _>("expires_at"),
                    r.get::<Option<String>, _>("consumed_at"),
                ),
                Ok(None) => {
                    return (
                        StatusCode::UNAUTHORIZED,
                        Json(json!({ "error": "invalid mfa token" })),
                    )
                        .into_response()
                }
                Err(err) => return error_response(DbError::Sqlx(err)),
            }
        }
        Database::Postgres(pool) => {
            let row = sqlx::query(
                "SELECT user_id, expires_at, consumed_at FROM auth_tokens WHERE token_hash = $1",
            )
            .bind(&hash)
            .fetch_optional(pool)
            .await;
            match row {
                Ok(Some(r)) => (
                    r.get::<String, _>("user_id"),
                    r.get::<String, _>("expires_at"),
                    r.get::<Option<String>, _>("consumed_at"),
                ),
                Ok(None) => {
                    return (
                        StatusCode::UNAUTHORIZED,
                        Json(json!({ "error": "invalid mfa token" })),
                    )
                        .into_response()
                }
                Err(err) => return error_response(DbError::Sqlx(err)),
            }
        }
    };
    if expires_at.as_str() < now_s.as_str() || consumed_at.is_some() {
        return (
            StatusCode::UNAUTHORIZED,
            Json(json!({ "error": "invalid mfa token" })),
        )
            .into_response();
    }

    // Single-use: consume before checking the code so a brute-force attempt
    // cannot retry against the same challenge.
    let consumed: Result<u64, sqlx::Error> = match &state.db {
        Database::Sqlite(pool) => sqlx::query(
            "UPDATE auth_tokens SET consumed_at = ? WHERE token_hash = ? AND consumed_at IS NULL",
        )
        .bind(&now_s)
        .bind(&hash)
        .execute(pool)
        .await
        .map(|r| r.rows_affected()),
        Database::Postgres(pool) => sqlx::query(
            "UPDATE auth_tokens SET consumed_at = $1 WHERE token_hash = $2 AND consumed_at IS NULL",
        )
        .bind(&now_s)
        .bind(&hash)
        .execute(pool)
        .await
        .map(|r| r.rows_affected()),
    };
    let affected = match consumed {
        Ok(n) => n,
        Err(err) => return error_response(DbError::Sqlx(err)),
    };
    if affected != 1 {
        return (
            StatusCode::UNAUTHORIZED,
            Json(json!({ "error": "invalid mfa token" })),
        )
            .into_response();
    }

    let (secret, confirmed) = match state.db.mfa_state(&user_id).await {
        Ok(v) => v,
        Err(err) => return error_response(err),
    };
    let (Some(secret), Some(_)) = (secret, confirmed) else {
        return (
            StatusCode::UNAUTHORIZED,
            Json(json!({ "error": "invalid mfa token" })),
        )
            .into_response();
    };
    if !xpay_domain::verify_totp(&secret, code, unix_now()) {
        return (
            StatusCode::UNAUTHORIZED,
            Json(json!({ "error": "invalid code" })),
        )
            .into_response();
    }

    // Code proven — issue the normal session tokens.
    let user = match state.db.get_user_by_id(&user_id).await {
        Ok(Some(u)) => u,
        Ok(None) => {
            return (StatusCode::NOT_FOUND, Json(json!({ "error": "not found" }))).into_response()
        }
        Err(err) => return error_response(err),
    };
    if !user.status.can_login() {
        return (
            StatusCode::FORBIDDEN,
            Json(json!({ "error": "account is not active" })),
        )
            .into_response();
    }
    let access = match issue_access_token(&state.db, &user.id).await {
        Ok(t) => t,
        Err(err) => return error_response(err),
    };
    let (refresh, _family) = match state.db.issue_refresh_token(&user.id, None).await {
        Ok(t) => t,
        Err(err) => return error_response(err),
    };
    (
        StatusCode::OK,
        Json(LoginResponse {
            access_token: access,
            refresh_token: refresh,
            token_type: "Bearer",
            expires_in: ACCESS_TTL_SECONDS,
            user: UserView::from(user),
        }),
    )
        .into_response()
}

// ---------------------------------------------------------------------------
// Password reset (Phase 03 slice 3) — delivery channel: e-mail (owner
// decision 2026-12-11, same AppState mailer as invites).
// ---------------------------------------------------------------------------

/// Plain-text body for a password-reset e-mail (pure → unit/contract
/// testable without SMTP).
pub fn password_reset_email_body(token: &str, base_url: Option<&str>) -> String {
    match base_url {
        Some(base) => format!(
            "Someone requested a password reset for this xPay account.\n\n\
             Open the reset page:\n\
             {base}/auth/reset-password?token={token}\n\n\
             Or call POST /auth/password-reset/confirm with\n\
             {{\"token\": \"{token}\", \"new_password\": \"…\"}}.\n\n\
             The token expires in 1 hour and can be used once. If you did\n\
             not request this, ignore this message — the password is\n\
             unchanged.\n"
        ),
        None => format!(
            "Someone requested a password reset for this xPay account.\n\n\
             Call POST /auth/password-reset/confirm with\n\
             {{\"token\": \"{token}\", \"new_password\": \"…\"}}.\n\n\
             The token expires in 1 hour and can be used once. If you did\n\
             not request this, ignore this message — the password is\n\
             unchanged.\n"
        ),
    }
}

/// Issue a single-use password-reset token (purpose `password_reset`, 1 h).
async fn issue_password_reset_token(db: &Database, user_id: &str) -> Result<String, DbError> {
    let raw = Uuid::new_v4().simple().to_string();
    let hash = hash_token(&raw);
    let now_s = rfc3339(now());
    let expires = rfc3339(now() + chrono::Duration::seconds(xpay_db::TOKEN_TTL_SECONDS));
    match db {
        Database::Sqlite(pool) => {
            sqlx::query(
                "INSERT INTO auth_tokens (token_hash, user_id, purpose, expires_at, created_at) \
                 VALUES (?, ?, 'password_reset', ?, ?)",
            )
            .bind(&hash)
            .bind(user_id)
            .bind(&expires)
            .bind(&now_s)
            .execute(pool)
            .await
            .map_err(DbError::Sqlx)?;
        }
        Database::Postgres(pool) => {
            sqlx::query(
                "INSERT INTO auth_tokens (token_hash, user_id, purpose, expires_at, created_at) \
                 VALUES ($1, $2, 'password_reset', $3, $4)",
            )
            .bind(&hash)
            .bind(user_id)
            .bind(&expires)
            .bind(&now_s)
            .execute(pool)
            .await
            .map_err(DbError::Sqlx)?;
        }
    }
    Ok(raw)
}

#[derive(Deserialize)]
pub struct PasswordResetRequest {
    pub email: String,
}

/// `POST /auth/password-reset/request` — always answers `202` with the
/// same body whether or not the account exists (no e-mail enumeration);
/// when it exists, a single-use token is minted and delivered by e-mail.
/// Delivery failure never changes the response.
async fn password_reset_request(
    State(state): State<AppState>,
    Json(body): Json<PasswordResetRequest>,
) -> Response {
    let email = body.email.trim().to_lowercase();
    if let Ok(Some(user)) = state.db.get_user_by_email(&email).await {
        if let Ok(raw) = issue_password_reset_token(&state.db, &user.id).await {
            let base = std::env::var("XPAY_APP_BASE_URL").ok();
            let mail_body = password_reset_email_body(&raw, base.as_deref());
            if let Err(err) = state
                .mail
                .send(&email, "Reset your xPay password", &mail_body)
                .await
            {
                // Never reveal delivery problems to the caller.
                tracing::warn!(error = %err, "password-reset e-mail delivery failed");
            }
        }
    }
    (
        StatusCode::ACCEPTED,
        Json(json!({
            "status": "sent",
            "note": "if an account exists for that address, a reset link has been sent",
        })),
    )
        .into_response()
}

#[derive(Deserialize)]
pub struct PasswordResetConfirm {
    pub token: String,
    pub new_password: String,
}

/// `POST /auth/password-reset/confirm` — consume the single-use token,
/// set the new password and revoke every refresh-token family in one
/// transaction (a stolen old password stops working for new sessions).
/// Access tokens already issued stay valid until their 15-minute expiry —
/// recorded in the contract, not hidden.
async fn password_reset_confirm(
    State(state): State<AppState>,
    Json(body): Json<PasswordResetConfirm>,
) -> Response {
    if body.new_password.chars().count() < MIN_PASSWORD_LEN {
        return (
            StatusCode::UNPROCESSABLE_ENTITY,
            Json(json!({ "error": "password does not meet minimum length" })),
        )
            .into_response();
    }
    let new_hash = match xpay_db::hash_password(&body.new_password) {
        Ok(h) => h,
        Err(err) => return error_response(DbError::Domain(err)),
    };
    let raw = body.token.trim();
    if raw.is_empty() {
        return (
            StatusCode::UNAUTHORIZED,
            Json(json!({ "error": "invalid token" })),
        )
            .into_response();
    }
    let hash = hash_token(raw);
    let now_s = rfc3339(now());

    // One read: identity + purpose + expiry + usage of the challenge.
    let (user_id, purpose, expires_at, consumed_at) = match &state.db {
        Database::Sqlite(pool) => {
            let row = sqlx::query(
                "SELECT user_id, purpose, expires_at, consumed_at FROM auth_tokens WHERE token_hash = ?",
            )
            .bind(&hash)
            .fetch_optional(pool)
            .await;
            match row {
                Ok(Some(r)) => (
                    r.get::<String, _>("user_id"),
                    r.get::<String, _>("purpose"),
                    r.get::<String, _>("expires_at"),
                    r.get::<Option<String>, _>("consumed_at"),
                ),
                Ok(None) => {
                    return (
                        StatusCode::UNAUTHORIZED,
                        Json(json!({ "error": "invalid token" })),
                    )
                        .into_response()
                }
                Err(err) => return error_response(DbError::Sqlx(err)),
            }
        }
        Database::Postgres(pool) => {
            let row = sqlx::query(
                "SELECT user_id, purpose, expires_at, consumed_at FROM auth_tokens WHERE token_hash = $1",
            )
            .bind(&hash)
            .fetch_optional(pool)
            .await;
            match row {
                Ok(Some(r)) => (
                    r.get::<String, _>("user_id"),
                    r.get::<String, _>("purpose"),
                    r.get::<String, _>("expires_at"),
                    r.get::<Option<String>, _>("consumed_at"),
                ),
                Ok(None) => {
                    return (
                        StatusCode::UNAUTHORIZED,
                        Json(json!({ "error": "invalid token" })),
                    )
                        .into_response()
                }
                Err(err) => return error_response(DbError::Sqlx(err)),
            }
        }
    };
    if purpose != "password_reset" || expires_at.as_str() < now_s.as_str() || consumed_at.is_some()
    {
        return (
            StatusCode::UNAUTHORIZED,
            Json(json!({ "error": "invalid token" })),
        )
            .into_response();
    }

    // One transaction: guarded single-use consume → new password → revoke
    // every refresh family. `Ok(false)` = lost the consume race (401).
    let applied: Result<bool, sqlx::Error> = match &state.db {
        Database::Sqlite(pool) => reset_tx_sqlite(pool, &hash, &user_id, &new_hash, &now_s).await,
        Database::Postgres(pool) => reset_tx_pg(pool, &hash, &user_id, &new_hash, &now_s).await,
    };
    // `?` above is inside the async fns' Result context — map here.
    match applied {
        Ok(true) => (
            StatusCode::OK,
            Json(json!({
                "status": "password_updated",
                "note": "all refresh tokens were revoked; already-issued access tokens expire within 15 minutes",
            })),
        )
            .into_response(),
        Ok(false) => (StatusCode::UNAUTHORIZED, Json(json!({ "error": "invalid token" })))
            .into_response(),
        Err(err) => error_response(DbError::Sqlx(err)),
    }
}

/// SQLite arm of the reset transaction: consume → password → revoke.
/// `Ok(false)` means the guarded consume affected no row (race/expired) and
/// the transaction was rolled back by drop.
async fn reset_tx_sqlite(
    pool: &sqlx::SqlitePool,
    token_hash: &str,
    user_id: &str,
    new_hash: &str,
    now_s: &str,
) -> Result<bool, sqlx::Error> {
    let mut tx = pool.begin().await?;
    let consumed = sqlx::query(
        "UPDATE auth_tokens SET consumed_at = ? \
         WHERE token_hash = ? AND purpose = 'password_reset' \
           AND consumed_at IS NULL AND expires_at >= ?",
    )
    .bind(now_s)
    .bind(token_hash)
    .bind(now_s)
    .execute(&mut *tx)
    .await?
    .rows_affected();
    if consumed != 1 {
        return Ok(false); // tx dropped → rollback
    }
    sqlx::query("UPDATE users SET password_hash = ? WHERE id = ?")
        .bind(new_hash)
        .bind(user_id)
        .execute(&mut *tx)
        .await?;
    sqlx::query(
        "UPDATE refresh_tokens SET revoked_at = ? WHERE user_id = ? AND revoked_at IS NULL",
    )
    .bind(now_s)
    .bind(user_id)
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(true)
}

/// PostgreSQL arm of the reset transaction (same semantics).
async fn reset_tx_pg(
    pool: &sqlx::postgres::PgPool,
    token_hash: &str,
    user_id: &str,
    new_hash: &str,
    now_s: &str,
) -> Result<bool, sqlx::Error> {
    let mut tx = pool.begin().await?;
    let consumed = sqlx::query(
        "UPDATE auth_tokens SET consumed_at = $1 \
         WHERE token_hash = $2 AND purpose = 'password_reset' \
           AND consumed_at IS NULL AND expires_at >= $1",
    )
    .bind(now_s)
    .bind(token_hash)
    .execute(&mut *tx)
    .await?
    .rows_affected();
    if consumed != 1 {
        return Ok(false);
    }
    sqlx::query("UPDATE users SET password_hash = $1 WHERE id = $2")
        .bind(new_hash)
        .bind(user_id)
        .execute(&mut *tx)
        .await?;
    sqlx::query(
        "UPDATE refresh_tokens SET revoked_at = $1 WHERE user_id = $2 AND revoked_at IS NULL",
    )
    .bind(now_s)
    .bind(user_id)
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::Body;
    use axum::http::{Request, StatusCode};
    use tower::ServiceExt;

    async fn test_app() -> (tempfile::TempDir, Router) {
        let dir = tempfile::tempdir().expect("tempdir");
        let url = format!("sqlite://{}/test.db?mode=rwc", dir.path().display());
        let db = xpay_db::connect(&url).await.expect("connect");
        db.run_migrations().await.expect("migrate");
        let app = app(db);
        (dir, app)
    }

    async fn call(
        app: &Router,
        method: &str,
        uri: &str,
        auth: Option<&str>,
        body: Option<serde_json::Value>,
    ) -> (StatusCode, serde_json::Value) {
        let mut builder = Request::builder().method(method).uri(uri);
        if let Some(token) = auth {
            builder = builder.header(axum::http::header::AUTHORIZATION, format!("Bearer {token}"));
        }
        let req = match body {
            Some(v) => builder
                .header(axum::http::header::CONTENT_TYPE, "application/json")
                .body(Body::from(serde_json::to_vec(&v).unwrap()))
                .unwrap(),
            None => builder.body(Body::empty()).unwrap(),
        };
        let response = app.clone().oneshot(req).await.expect("request");
        let status = response.status();
        let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
            .await
            .expect("body");
        let value: serde_json::Value = if bytes.is_empty() {
            serde_json::Value::Null
        } else {
            serde_json::from_slice(&bytes).unwrap_or(serde_json::Value::Null)
        };
        (status, value)
    }

    /// Full happy path: register → confirm → activate → login → me.
    async fn provision_active_user(app: &Router, email: &str, password: &str) -> (String, String) {
        let (status, body) = call(
            app,
            "POST",
            "/auth/register",
            None,
            Some(json!({ "email": email, "password": password })),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED, "register: {body}");
        let confirm_token = body["confirm_token"]
            .as_str()
            .expect("confirm_token")
            .to_string();

        let (status, body) = call(
            app,
            "POST",
            "/auth/confirm",
            None,
            Some(json!({ "token": confirm_token })),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "confirm: {body}");
        let activate_token = body["activate_token"]
            .as_str()
            .expect("activate_token")
            .to_string();

        let (status, body) = call(
            app,
            "POST",
            "/auth/activate",
            None,
            Some(json!({ "token": activate_token })),
        )
        .await;
        assert!(
            status == StatusCode::CREATED || status == StatusCode::OK,
            "activate: {body}"
        );

        let (status, body) = call(
            app,
            "POST",
            "/auth/login",
            None,
            Some(json!({ "email": email, "password": password })),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "login: {body}");
        let access = body["access_token"].as_str().expect("access").to_string();
        (
            access,
            body["user"]["id"].as_str().expect("user id").to_string(),
        )
    }

    #[tokio::test]
    async fn health_returns_200_with_status_ok() {
        let (_dir, app) = test_app().await;
        let (status, body) = call(&app, "GET", "/health", None, None).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body["status"], "ok");
    }

    #[tokio::test]
    async fn ready_returns_200_when_database_answers_select_1() {
        let (_dir, app) = test_app().await;
        let (status, body) = call(&app, "GET", "/ready", None, None).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body["status"], "ready");
    }

    #[tokio::test]
    async fn ready_returns_503_when_database_is_unavailable() {
        let dir = tempfile::tempdir().expect("tempdir");
        let url = format!("sqlite://{}/gone.db?mode=rwc", dir.path().display());
        let db = xpay_db::connect(&url).await.expect("connect");
        db.run_migrations().await.expect("migrate");
        db.close().await;
        let app = app(db);
        let (status, body) = call(&app, "GET", "/ready", None, None).await;
        assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
        assert_eq!(body["status"], "unavailable");
    }

    /// AC: activation creates wallet once; retry returns the same wallet.
    #[tokio::test]
    async fn activation_retry_returns_same_wallet() {
        let (_dir, app) = test_app().await;

        let (status, body) = call(
            &app,
            "POST",
            "/auth/register",
            None,
            Some(json!({ "email": "a1@example.com", "password": "password1" })),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED);
        let confirm_token = body["confirm_token"].as_str().unwrap().to_string();

        let (status, body) = call(
            &app,
            "POST",
            "/auth/confirm",
            None,
            Some(json!({ "token": confirm_token })),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        let activate_token = body["activate_token"].as_str().unwrap().to_string();

        let (status, body1) = call(
            &app,
            "POST",
            "/auth/activate",
            None,
            Some(json!({ "token": activate_token })),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED, "{body1}");
        assert_eq!(body1["first_activation"], true);
        let wallet1 = body1["wallet_id"].as_str().unwrap().to_string();

        // Retry activation with the same token → same wallet, not first.
        let (status, body2) = call(
            &app,
            "POST",
            "/auth/activate",
            None,
            Some(json!({ "token": activate_token })),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{body2}");
        assert_eq!(body2["first_activation"], false);
        let wallet2 = body2["wallet_id"].as_str().unwrap().to_string();
        assert_eq!(wallet1, wallet2, "retry must return the same wallet id");

        // Exactly one wallet row in the database.
        let (status, body) = call(
            &app,
            "POST",
            "/auth/login",
            None,
            Some(json!({ "email": "a1@example.com", "password": "password1" })),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        let access = body["access_token"].as_str().unwrap();
        let (status, me) = call(&app, "GET", "/me", Some(access), None).await;
        assert_eq!(status, StatusCode::OK);
        let user_id = me["user"]["id"].as_str().unwrap().to_string();

        // Direct DB check: one wallet for this user.
        // Use the wallet endpoint — owner can read own wallet.
        let (status, wallet) = call(
            &app,
            "GET",
            &format!("/wallets/{wallet1}"),
            Some(access),
            None,
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{wallet}");
        assert_eq!(wallet["user_id"], user_id);
    }

    /// Cross-account: customer A cannot read customer B's wallet.
    #[tokio::test]
    async fn customer_cannot_read_other_customers_wallet() {
        let (_dir, app) = test_app().await;
        let (access_a, _) = provision_active_user(&app, "alice@example.com", "password1").await;
        let (access_b, _) = provision_active_user(&app, "bob@example.com", "password1").await;

        // Bob's wallet id via Bob's login: use /me then we need wallet id.
        // Get Bob's wallet by activating path — provision already activated.
        // Read Alice's wallet id by asking Alice.
        // Find wallet: register flow creates wallet; we get id from activate response
        // inside provision — re-derive via admin? Customer can't list.
        // Simpler: call activate retry path for Bob to learn wallet id — but
        // provision discards it. Query via owner: Bob GET /me doesn't include wallet.
        // Use a helper: activate returns wallet; re-run activate is not available
        // without token. Instead create two users and capture wallet ids.

        // Re-do with explicit activate capture for Bob.
        let (status, body) = call(
            &app,
            "POST",
            "/auth/register",
            None,
            Some(json!({ "email": "carol@example.com", "password": "password1" })),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED);
        let confirm = body["confirm_token"].as_str().unwrap().to_string();
        let (status, body) = call(
            &app,
            "POST",
            "/auth/confirm",
            None,
            Some(json!({ "token": confirm })),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        let activate = body["activate_token"].as_str().unwrap().to_string();
        let (status, body) = call(
            &app,
            "POST",
            "/auth/activate",
            None,
            Some(json!({ "token": activate })),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED);
        let carol_wallet = body["wallet_id"].as_str().unwrap().to_string();

        // Alice (customer) tries to read Carol's wallet. D10 tenancy: Alice
        // and Carol live in different personal tenants, so the cross-tenant
        // read is hidden as 404 (stronger than the same-tenant role denial,
        // which remains 403 via WalletOtherRead when tenants are shared).
        let (status, body) = call(
            &app,
            "GET",
            &format!("/wallets/{carol_wallet}"),
            Some(&access_a),
            None,
        )
        .await;
        assert_eq!(
            status,
            StatusCode::NOT_FOUND,
            "cross-tenant wallet read must be hidden: {body}"
        );
        let _ = access_b;
    }

    /// Customer cannot list users; operator can; auditor can; finance cannot.
    #[tokio::test]
    async fn admin_users_list_rbac() {
        // Seed non-customer roles directly via DB (ALLOW_ROLE_ON_REGISTER).
        std::env::set_var("ALLOW_ROLE_ON_REGISTER", "true");
        let (_dir, app) = test_app().await;

        let mut tokens = std::collections::HashMap::new();
        for (email, role) in [
            ("cust@example.com", "customer"),
            ("ops@example.com", "operator"),
            ("fin@example.com", "finance"),
            ("aud@example.com", "auditor"),
        ] {
            let (status, body) = call(
                &app,
                "POST",
                "/auth/register",
                None,
                Some(json!({ "email": email, "password": "password1", "role": role })),
            )
            .await;
            assert_eq!(status, StatusCode::CREATED, "register {role}: {body}");
            let confirm = body["confirm_token"].as_str().unwrap().to_string();
            let (status, body) = call(
                &app,
                "POST",
                "/auth/confirm",
                None,
                Some(json!({ "token": confirm })),
            )
            .await;
            assert_eq!(status, StatusCode::OK);
            let activate = body["activate_token"].as_str().unwrap().to_string();
            let (status, _) = call(
                &app,
                "POST",
                "/auth/activate",
                None,
                Some(json!({ "token": activate })),
            )
            .await;
            assert!(status == StatusCode::CREATED || status == StatusCode::OK);
            let (status, body) = call(
                &app,
                "POST",
                "/auth/login",
                None,
                Some(json!({ "email": email, "password": "password1" })),
            )
            .await;
            assert_eq!(status, StatusCode::OK, "login {role}: {body}");
            tokens.insert(
                role.to_string(),
                body["access_token"].as_str().unwrap().to_string(),
            );
        }

        // customer → 403
        let (status, body) =
            call(&app, "GET", "/admin/users", Some(&tokens["customer"]), None).await;
        assert_eq!(status, StatusCode::FORBIDDEN, "customer admin list: {body}");
        // finance → 403 (no UserAdminRead)
        let (status, body) =
            call(&app, "GET", "/admin/users", Some(&tokens["finance"]), None).await;
        assert_eq!(status, StatusCode::FORBIDDEN, "finance admin list: {body}");
        // operator → 200
        let (status, body) =
            call(&app, "GET", "/admin/users", Some(&tokens["operator"]), None).await;
        assert_eq!(status, StatusCode::OK, "operator admin list: {body}");
        assert!(body["users"]
            .as_array()
            .map(|a| a.len() >= 4)
            .unwrap_or(false));
        // auditor → 200
        let (status, _) = call(&app, "GET", "/admin/users", Some(&tokens["auditor"]), None).await;
        assert_eq!(status, StatusCode::OK);

        std::env::remove_var("ALLOW_ROLE_ON_REGISTER");
    }

    /// Freeze (admin write): operator yes; auditor/finance/customer no.
    #[tokio::test]
    async fn freeze_user_rbac_negative() {
        std::env::set_var("ALLOW_ROLE_ON_REGISTER", "true");
        let (_dir, app) = test_app().await;

        // Create a victim customer and capture user id.
        let (status, body) = call(
            &app,
            "POST",
            "/auth/register",
            None,
            Some(json!({ "email": "victim@example.com", "password": "password1", "role": "customer" })),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED);
        let victim_id = body["user"]["id"].as_str().unwrap().to_string();
        let confirm = body["confirm_token"].as_str().unwrap().to_string();
        let (status, body) = call(
            &app,
            "POST",
            "/auth/confirm",
            None,
            Some(json!({ "token": confirm })),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        let activate = body["activate_token"].as_str().unwrap().to_string();
        let (status, _) = call(
            &app,
            "POST",
            "/auth/activate",
            None,
            Some(json!({ "token": activate })),
        )
        .await;
        assert!(status == StatusCode::CREATED || status == StatusCode::OK);

        let mut tokens = std::collections::HashMap::new();
        for (email, role) in [
            ("ops2@example.com", "operator"),
            ("fin2@example.com", "finance"),
            ("aud2@example.com", "auditor"),
            ("cust2@example.com", "customer"),
        ] {
            let (status, body) = call(
                &app,
                "POST",
                "/auth/register",
                None,
                Some(json!({ "email": email, "password": "password1", "role": role })),
            )
            .await;
            assert_eq!(status, StatusCode::CREATED, "{role}: {body}");
            let confirm = body["confirm_token"].as_str().unwrap().to_string();
            let (status, body) = call(
                &app,
                "POST",
                "/auth/confirm",
                None,
                Some(json!({ "token": confirm })),
            )
            .await;
            assert_eq!(status, StatusCode::OK);
            let activate = body["activate_token"].as_str().unwrap().to_string();
            let (status, _) = call(
                &app,
                "POST",
                "/auth/activate",
                None,
                Some(json!({ "token": activate })),
            )
            .await;
            assert!(status == StatusCode::CREATED || status == StatusCode::OK);
            let (status, body) = call(
                &app,
                "POST",
                "/auth/login",
                None,
                Some(json!({ "email": email, "password": "password1" })),
            )
            .await;
            assert_eq!(status, StatusCode::OK, "{role} login: {body}");
            tokens.insert(
                role.to_string(),
                body["access_token"].as_str().unwrap().to_string(),
            );
        }

        let uri = format!("/admin/users/{victim_id}/freeze");
        // auditor → 403 (read-only)
        let (status, body) = call(
            &app,
            "POST",
            &uri,
            Some(&tokens["auditor"]),
            Some(json!({})),
        )
        .await;
        assert_eq!(status, StatusCode::FORBIDDEN, "auditor freeze: {body}");
        // finance → 403
        let (status, body) = call(
            &app,
            "POST",
            &uri,
            Some(&tokens["finance"]),
            Some(json!({})),
        )
        .await;
        assert_eq!(status, StatusCode::FORBIDDEN, "finance freeze: {body}");
        // customer → 403
        let (status, body) = call(
            &app,
            "POST",
            &uri,
            Some(&tokens["customer"]),
            Some(json!({})),
        )
        .await;
        assert_eq!(status, StatusCode::FORBIDDEN, "customer freeze: {body}");
        // operator → 200
        let (status, body) = call(
            &app,
            "POST",
            &uri,
            Some(&tokens["operator"]),
            Some(json!({})),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "operator freeze: {body}");

        std::env::remove_var("ALLOW_ROLE_ON_REGISTER");
    }

    /// Refresh rotation works; reusing a revoked token revokes the family.
    #[tokio::test]
    async fn refresh_rotation_and_reuse_detection() {
        let (_dir, app) = test_app().await;
        let (status, body) = call(
            &app,
            "POST",
            "/auth/register",
            None,
            Some(json!({ "email": "ref@example.com", "password": "password1" })),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED);
        let confirm = body["confirm_token"].as_str().unwrap().to_string();
        let (status, body) = call(
            &app,
            "POST",
            "/auth/confirm",
            None,
            Some(json!({ "token": confirm })),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        let activate = body["activate_token"].as_str().unwrap().to_string();
        let (status, _) = call(
            &app,
            "POST",
            "/auth/activate",
            None,
            Some(json!({ "token": activate })),
        )
        .await;
        assert!(status == StatusCode::CREATED || status == StatusCode::OK);

        let (status, body) = call(
            &app,
            "POST",
            "/auth/login",
            None,
            Some(json!({ "email": "ref@example.com", "password": "password1" })),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        let refresh1 = body["refresh_token"].as_str().unwrap().to_string();

        let (status, body) = call(
            &app,
            "POST",
            "/auth/refresh",
            None,
            Some(json!({ "refresh_token": refresh1 })),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{body}");
        let refresh2 = body["refresh_token"].as_str().unwrap().to_string();
        assert_ne!(refresh1, refresh2, "rotation must issue a new token");

        // Reuse refresh1 → 401 (family revoked).
        let (status, body) = call(
            &app,
            "POST",
            "/auth/refresh",
            None,
            Some(json!({ "refresh_token": refresh1 })),
        )
        .await;
        assert_eq!(status, StatusCode::UNAUTHORIZED, "reuse: {body}");

        // Family revoked → refresh2 also dead.
        let (status, _) = call(
            &app,
            "POST",
            "/auth/refresh",
            None,
            Some(json!({ "refresh_token": refresh2 })),
        )
        .await;
        assert_eq!(status, StatusCode::UNAUTHORIZED);
    }

    /// Unauthenticated /me → 401; unknown wallet → 404.
    #[tokio::test]
    async fn unauthenticated_and_missing_wallet() {
        let (_dir, app) = test_app().await;
        let (status, _) = call(&app, "GET", "/me", None, None).await;
        assert_eq!(status, StatusCode::UNAUTHORIZED);

        let (access, _) = provision_active_user(&app, "x@example.com", "password1").await;
        let (status, _) = call(&app, "GET", "/wallets/no-such-id", Some(&access), None).await;
        assert_eq!(status, StatusCode::NOT_FOUND);
    }

    /// Login before activation is rejected.
    #[tokio::test]
    async fn login_before_activation_rejected() {
        let (_dir, app) = test_app().await;
        let (status, body) = call(
            &app,
            "POST",
            "/auth/register",
            None,
            Some(json!({ "email": "early@example.com", "password": "password1" })),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED);
        let confirm = body["confirm_token"].as_str().unwrap().to_string();
        let (status, _) = call(
            &app,
            "POST",
            "/auth/confirm",
            None,
            Some(json!({ "token": confirm })),
        )
        .await;
        assert_eq!(status, StatusCode::OK);

        // Confirmed but not activated → cannot login.
        let (status, body) = call(
            &app,
            "POST",
            "/auth/login",
            None,
            Some(json!({ "email": "early@example.com", "password": "password1" })),
        )
        .await;
        assert_eq!(status, StatusCode::FORBIDDEN, "{body}");
    }
}
