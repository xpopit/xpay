//! Identity persistence: users, confirmation/activation tokens, wallets.
//!
//! Activation is idempotent at the database layer: `wallets.user_id` is
//! UNIQUE, and [`IdentityStore::activate`] runs the user-status update, the
//! wallet insert (ON CONFLICT / pre-check), and the outbox row in **one**
//! transaction. A retry after success returns the original wallet id.

use argon2::password_hash::{rand_core::OsRng, PasswordHash, PasswordHasher, SaltString};
use argon2::{Argon2, PasswordVerifier};
use chrono::Utc;
use sqlx::Row;
use uuid::Uuid;
use xpay_domain::{DomainError, Role, UserStatus, WalletStatus};

use crate::{Database, DbError};

/// Minimum password length for registration (demo policy until a stronger
/// owner-approved policy lands with MFA/KYC).
pub const MIN_PASSWORD_LEN: usize = 8;

/// How long confirm/activate tokens stay valid.
pub const TOKEN_TTL_SECONDS: i64 = 3600;

/// A registered user row as loaded from the database.
#[derive(Debug, Clone)]
pub struct UserRow {
    pub id: String,
    pub email: String,
    pub password_hash: String,
    pub display_name: Option<String>,
    pub status: UserStatus,
    pub role: Role,
    pub created_at: String,
    pub confirmed_at: Option<String>,
    pub activated_at: Option<String>,
}

/// A wallet row.
#[derive(Debug, Clone)]
pub struct WalletRow {
    pub id: String,
    pub user_id: String,
    /// Tenant the wallet belongs to (D10 shared-schema tenancy).
    pub tenant_id: String,
    pub status: WalletStatus,
    pub created_at: String,
}

/// Result of a successful activate command: always the one wallet for the user.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActivationResult {
    pub user_id: String,
    pub wallet_id: String,
    /// Personal tenant created (or pre-existing) alongside the wallet.
    pub tenant_id: String,
    /// True when this call performed the first activation (created the wallet).
    /// False when a retry returned the already-created wallet.
    pub first_activation: bool,
}

fn now_rfc3339() -> String {
    Utc::now().to_rfc3339()
}

fn expires_rfc3339(ttl_seconds: i64) -> String {
    (Utc::now() + chrono::Duration::seconds(ttl_seconds)).to_rfc3339()
}

/// Hash a password with Argon2id (demo cost parameters; production cost
/// hardening is a later security pass).
pub fn hash_password(password: &str) -> Result<String, DomainError> {
    if password.chars().count() < MIN_PASSWORD_LEN {
        return Err(DomainError::WeakPassword);
    }
    let salt = SaltString::generate(&mut OsRng);
    let hash = Argon2::default()
        .hash_password(password.as_bytes(), &salt)
        .map_err(|err| DomainError::InvalidConfig {
            field: "password",
            reason: err.to_string(),
        })?;
    Ok(hash.to_string())
}

/// Verify a password against a stored Argon2id hash.
pub fn verify_password(password: &str, password_hash: &str) -> bool {
    PasswordHash::new(password_hash)
        .map(|parsed| {
            Argon2::default()
                .verify_password(password.as_bytes(), &parsed)
                .is_ok()
        })
        .unwrap_or(false)
}

/// Generate an opaque token and its SHA-256 hex digest (store only the digest).
pub fn new_token() -> (String, String) {
    let raw = Uuid::new_v4().simple().to_string();
    let hash = hash_token(&raw);
    (raw, hash)
}

/// SHA-256 hex digest of a raw token.
pub fn hash_token(raw: &str) -> String {
    use sha2::{Digest, Sha256};
    let mut hasher = Sha256::new();
    hasher.update(raw.as_bytes());
    hex::encode(hasher.finalize())
}

fn map_sqlx(err: sqlx::Error) -> DbError {
    DbError::Sqlx(err)
}

impl Database {
    /// Insert a new user in `pending_confirmation` status and mint a
    /// `confirm` token. Email is unique — duplicate registration fails.
    pub async fn register_user(
        &self,
        email: &str,
        password: &str,
        display_name: Option<&str>,
        role: Role,
    ) -> Result<(UserRow, String), DbError> {
        let email = email.trim().to_lowercase();
        if email.is_empty() || !email.contains('@') {
            return Err(DomainError::InvalidEmail(email).into());
        }
        let password_hash = hash_password(password).map_err(DbError::Domain)?;

        let user_id = Uuid::new_v4().to_string();
        let (confirm_raw, confirm_hash) = new_token();
        let now = now_rfc3339();
        let expires = expires_rfc3339(TOKEN_TTL_SECONDS);

        // Single transaction: user row + confirm token.
        match self {
            Database::Sqlite(pool) => {
                let mut tx = pool.begin().await.map_err(map_sqlx)?;
                sqlx::query(
                    "INSERT INTO users (id, email, password_hash, display_name, status, role, created_at) \
                     VALUES (?, ?, ?, ?, 'pending_confirmation', ?, ?)",
                )
                .bind(&user_id)
                .bind(&email)
                .bind(&password_hash)
                .bind(display_name)
                .bind(role.as_str())
                .bind(&now)
                .execute(&mut *tx)
                .await
                .map_err(map_sqlx)?;

                sqlx::query(
                    "INSERT INTO auth_tokens (token_hash, user_id, purpose, expires_at, created_at) \
                     VALUES (?, ?, 'confirm', ?, ?)",
                )
                .bind(&confirm_hash)
                .bind(&user_id)
                .bind(&expires)
                .bind(&now)
                .execute(&mut *tx)
                .await
                .map_err(map_sqlx)?;

                tx.commit().await.map_err(map_sqlx)?;
            }
            Database::Postgres(pool) => {
                let mut tx = pool.begin().await.map_err(map_sqlx)?;
                sqlx::query(
                    "INSERT INTO users (id, email, password_hash, display_name, status, role, created_at) \
                     VALUES ($1, $2, $3, $4, 'pending_confirmation', $5, $6)",
                )
                .bind(&user_id)
                .bind(&email)
                .bind(&password_hash)
                .bind(display_name)
                .bind(role.as_str())
                .bind(&now)
                .execute(&mut *tx)
                .await
                .map_err(map_sqlx)?;

                sqlx::query(
                    "INSERT INTO auth_tokens (token_hash, user_id, purpose, expires_at, created_at) \
                     VALUES ($1, $2, 'confirm', $3, $4)",
                )
                .bind(&confirm_hash)
                .bind(&user_id)
                .bind(&expires)
                .bind(&now)
                .execute(&mut *tx)
                .await
                .map_err(map_sqlx)?;

                tx.commit().await.map_err(map_sqlx)?;
            }
        }

        let user = self
            .get_user_by_id(&user_id)
            .await?
            .ok_or_else(|| DbError::Domain(DomainError::NotFound))?;
        Ok((user, confirm_raw))
    }

    /// Consume a `confirm` token and move the user to `confirmed`,
    /// minting an `activate` token. Idempotent-ish: a consumed token fails;
    /// calling confirm twice with the same raw token is rejected.
    pub async fn confirm_registration(
        &self,
        raw_token: &str,
    ) -> Result<(UserRow, String), DbError> {
        let token_hash = hash_token(raw_token);
        let now = now_rfc3339();
        let activate_expires = expires_rfc3339(TOKEN_TTL_SECONDS);

        // Load + validate token first (both engines share the same SQL with
        // different placeholders — branch for placeholder style).
        let (user_id, purpose, expires_at, consumed_at) = match self {
            Database::Sqlite(pool) => {
                let row = sqlx::query(
                    "SELECT user_id, purpose, expires_at, consumed_at FROM auth_tokens WHERE token_hash = ?",
                )
                .bind(&token_hash)
                .fetch_optional(pool)
                .await
                .map_err(map_sqlx)?
                .ok_or_else(|| DbError::Domain(DomainError::InvalidToken))?;
                (
                    row.get::<String, _>("user_id"),
                    row.get::<String, _>("purpose"),
                    row.get::<String, _>("expires_at"),
                    row.get::<Option<String>, _>("consumed_at"),
                )
            }
            Database::Postgres(pool) => {
                let row = sqlx::query(
                    "SELECT user_id, purpose, expires_at, consumed_at FROM auth_tokens WHERE token_hash = $1",
                )
                .bind(&token_hash)
                .fetch_optional(pool)
                .await
                .map_err(map_sqlx)?
                .ok_or_else(|| DbError::Domain(DomainError::InvalidToken))?;
                (
                    row.get::<String, _>("user_id"),
                    row.get::<String, _>("purpose"),
                    row.get::<String, _>("expires_at"),
                    row.get::<Option<String>, _>("consumed_at"),
                )
            }
        };

        if purpose != "confirm" || consumed_at.is_some() || expires_at.as_str() < now.as_str() {
            return Err(DomainError::InvalidToken.into());
        }

        let (activate_raw, activate_hash) = new_token();

        match self {
            Database::Sqlite(pool) => {
                let mut tx = pool.begin().await.map_err(map_sqlx)?;
                // Optimistic: only consume if still unconsumed.
                let affected = sqlx::query(
                    "UPDATE auth_tokens SET consumed_at = ? \
                     WHERE token_hash = ? AND consumed_at IS NULL",
                )
                .bind(&now)
                .bind(&token_hash)
                .execute(&mut *tx)
                .await
                .map_err(map_sqlx)?
                .rows_affected();
                if affected != 1 {
                    return Err(DomainError::InvalidToken.into());
                }

                sqlx::query(
                    "UPDATE users SET status = 'confirmed', confirmed_at = ? WHERE id = ? AND status = 'pending_confirmation'",
                )
                .bind(&now)
                .bind(&user_id)
                .execute(&mut *tx)
                .await
                .map_err(map_sqlx)?;

                sqlx::query(
                    "INSERT INTO auth_tokens (token_hash, user_id, purpose, expires_at, created_at) \
                     VALUES (?, ?, 'activate', ?, ?)",
                )
                .bind(&activate_hash)
                .bind(&user_id)
                .bind(&activate_expires)
                .bind(&now)
                .execute(&mut *tx)
                .await
                .map_err(map_sqlx)?;

                tx.commit().await.map_err(map_sqlx)?;
            }
            Database::Postgres(pool) => {
                let mut tx = pool.begin().await.map_err(map_sqlx)?;
                let affected = sqlx::query(
                    "UPDATE auth_tokens SET consumed_at = $1 \
                     WHERE token_hash = $2 AND consumed_at IS NULL",
                )
                .bind(&now)
                .bind(&token_hash)
                .execute(&mut *tx)
                .await
                .map_err(map_sqlx)?
                .rows_affected();
                if affected != 1 {
                    return Err(DomainError::InvalidToken.into());
                }

                sqlx::query(
                    "UPDATE users SET status = 'confirmed', confirmed_at = $1 \
                     WHERE id = $2 AND status = 'pending_confirmation'",
                )
                .bind(&now)
                .bind(&user_id)
                .execute(&mut *tx)
                .await
                .map_err(map_sqlx)?;

                sqlx::query(
                    "INSERT INTO auth_tokens (token_hash, user_id, purpose, expires_at, created_at) \
                     VALUES ($1, $2, 'activate', $3, $4)",
                )
                .bind(&activate_hash)
                .bind(&user_id)
                .bind(&activate_expires)
                .bind(&now)
                .execute(&mut *tx)
                .await
                .map_err(map_sqlx)?;

                tx.commit().await.map_err(map_sqlx)?;
            }
        }

        let user = self
            .get_user_by_id(&user_id)
            .await?
            .ok_or_else(|| DbError::Domain(DomainError::NotFound))?;
        Ok((user, activate_raw))
    }

    /// Activate a confirmed user: set `active`, ensure exactly one wallet,
    /// write zero balances for the demo synthetic assets, and append an
    /// outbox event — all in one transaction.
    ///
    /// **Idempotent:** calling again after success returns the same
    /// `wallet_id` with `first_activation = false` (ARCHITECTURE: activation
    /// creates wallet/account records once; retry gets the same wallet).
    pub async fn activate_user(&self, raw_token: &str) -> Result<ActivationResult, DbError> {
        let token_hash = hash_token(raw_token);
        let now = now_rfc3339();

        let user_id = {
            let loaded = match self {
                Database::Sqlite(pool) => {
                    sqlx::query(
                        "SELECT user_id, purpose, expires_at, consumed_at FROM auth_tokens WHERE token_hash = ?",
                    )
                    .bind(&token_hash)
                    .fetch_optional(pool)
                    .await
                    .map_err(map_sqlx)?
                    .map(|row| {
                        (
                            row.get::<String, _>("user_id"),
                            row.get::<String, _>("purpose"),
                            row.get::<String, _>("expires_at"),
                        )
                    })
                }
                Database::Postgres(pool) => {
                    sqlx::query(
                        "SELECT user_id, purpose, expires_at, consumed_at FROM auth_tokens WHERE token_hash = $1",
                    )
                    .bind(&token_hash)
                    .fetch_optional(pool)
                    .await
                    .map_err(map_sqlx)?
                    .map(|row| {
                        (
                            row.get::<String, _>("user_id"),
                            row.get::<String, _>("purpose"),
                            row.get::<String, _>("expires_at"),
                        )
                    })
                }
            };
            let (user_id, purpose, expires_at) =
                loaded.ok_or_else(|| DbError::Domain(DomainError::InvalidToken))?;
            // Activate token may be reused for retries (idempotent activation):
            // we do NOT require consumed_at IS NULL for the activate path —
            // but the token must be the right purpose and unexpired.
            if purpose != "activate" || expires_at.as_str() < now.as_str() {
                return Err(DomainError::InvalidToken.into());
            }
            user_id
        };

        // Check user state before opening the write transaction.
        let user = self
            .get_user_by_id(&user_id)
            .await?
            .ok_or_else(|| DbError::Domain(DomainError::NotFound))?;

        if !user.status.can_activate() {
            return Err(DomainError::InvalidUserState.into());
        }

        // Fast path: already activated — return existing wallet without
        // rewriting anything (retry must get the same wallet). The wallet
        // carries the personal tenant created by the first activation (or
        // by the 0004 backfill).
        if let Some(wallet) = self.get_wallet_by_user_unscoped(&user_id).await? {
            return Ok(ActivationResult {
                user_id,
                wallet_id: wallet.id,
                tenant_id: wallet.tenant_id,
                first_activation: false,
            });
        }

        let wallet_id = Uuid::new_v4().to_string();
        let event_id = Uuid::new_v4().to_string();
        let personal_tenant = Database::personal_tenant_id(&user_id);
        let payload = serde_json::json!({
            "user_id": user_id,
            "wallet_id": wallet_id,
            "tenant_id": personal_tenant.as_str(),
            "activated_at": now,
        })
        .to_string();

        // Demo synthetic assets only (D02 pending): integer atomic units.
        let synthetic_assets = ["USDS", "THBS", "GOLDS"];

        match self {
            Database::Sqlite(pool) => {
                let mut tx = pool.begin().await.map_err(map_sqlx)?;

                // Mark activate token consumed (best-effort; retries use the
                // fast path above once the wallet exists).
                sqlx::query(
                    "UPDATE auth_tokens SET consumed_at = ? WHERE token_hash = ? AND consumed_at IS NULL",
                )
                .bind(&now)
                .bind(&token_hash)
                .execute(&mut *tx)
                .await
                .map_err(map_sqlx)?;

                // Status transition: only from confirmed (or already active
                // with no wallet — recovery path).
                let affected = sqlx::query(
                    "UPDATE users SET status = 'active', activated_at = COALESCE(activated_at, ?) \
                     WHERE id = ? AND status IN ('confirmed', 'active')",
                )
                .bind(&now)
                .bind(&user_id)
                .execute(&mut *tx)
                .await
                .map_err(map_sqlx)?
                .rows_affected();
                if affected != 1 {
                    return Err(DomainError::InvalidUserState.into());
                }

                // Personal tenant + owner membership, same transaction as the
                // wallet. A pre-existing tenant (0004 backfill, or a
                // concurrent activation that already committed) skips both
                // inserts: every creation path writes them atomically, so the
                // membership is already there.
                let tenant_name = user
                    .display_name
                    .clone()
                    .unwrap_or_else(|| user.email.clone());
                // INSERT OR IGNORE (not a bare INSERT + error match): on
                // PostgreSQL a unique violation aborts the whole transaction
                // (25P02), so conflict handling must not go through ERROR.
                let inserted = sqlx::query(
                    "INSERT OR IGNORE INTO tenants (id, slug, name, status, plan, settings_json, created_at, updated_at) \
                     VALUES (?, ?, ?, 'active', 'free', '{}', ?, ?)",
                )
                .bind(&personal_tenant)
                .bind(&personal_tenant)
                .bind(&tenant_name)
                .bind(&now)
                .bind(&now)
                .execute(&mut *tx)
                .await
                .map_err(map_sqlx)?
                .rows_affected();
                if inserted == 1 {
                    sqlx::query(
                        "INSERT INTO tenant_members (tenant_id, user_id, role, status, created_at) \
                         VALUES (?, ?, 'owner', 'active', ?)",
                    )
                    .bind(&personal_tenant)
                    .bind(&user_id)
                    .bind(&now)
                    .execute(&mut *tx)
                    .await
                    .map_err(map_sqlx)?;
                }

                // INSERT wallet; if UNIQUE(user_id) loses a race, roll back
                // and let the caller re-read the winner's wallet.
                let insert_wallet = sqlx::query(
                    "INSERT INTO wallets (id, user_id, tenant_id, status, created_at) \
                     VALUES (?, ?, ?, 'active', ?)",
                )
                .bind(&wallet_id)
                .bind(&user_id)
                .bind(&personal_tenant)
                .bind(&now)
                .execute(&mut *tx)
                .await;

                let first = match insert_wallet {
                    Ok(_) => true,
                    Err(sqlx::Error::Database(db_err)) if db_err.is_unique_violation() => false,
                    Err(err) => return Err(map_sqlx(err)),
                };

                if !first {
                    // Another activate won the race — commit nothing new;
                    // return the winner's wallet.
                    tx.rollback().await.map_err(map_sqlx)?;
                    let wallet = self
                        .get_wallet_by_user_unscoped(&user_id)
                        .await?
                        .ok_or_else(|| DbError::Domain(DomainError::NotFound))?;
                    return Ok(ActivationResult {
                        user_id,
                        wallet_id: wallet.id,
                        tenant_id: wallet.tenant_id,
                        first_activation: false,
                    });
                }

                for asset in synthetic_assets {
                    sqlx::query(
                        "INSERT INTO wallet_balances (wallet_id, asset, available, reserved, locked, pending) \
                         VALUES (?, ?, 0, 0, 0, 0)",
                    )
                    .bind(&wallet_id)
                    .bind(asset)
                    .execute(&mut *tx)
                    .await
                    .map_err(map_sqlx)?;
                }

                sqlx::query(
                    "INSERT INTO outbox_events (id, event_type, payload, created_at, published_at) \
                     VALUES (?, 'user.activated', ?, ?, NULL)",
                )
                .bind(&event_id)
                .bind(&payload)
                .bind(&now)
                .execute(&mut *tx)
                .await
                .map_err(map_sqlx)?;

                tx.commit().await.map_err(map_sqlx)?;
            }
            Database::Postgres(pool) => {
                let mut tx = pool.begin().await.map_err(map_sqlx)?;

                sqlx::query(
                    "UPDATE auth_tokens SET consumed_at = $1 WHERE token_hash = $2 AND consumed_at IS NULL",
                )
                .bind(&now)
                .bind(&token_hash)
                .execute(&mut *tx)
                .await
                .map_err(map_sqlx)?;

                let affected = sqlx::query(
                    "UPDATE users SET status = 'active', activated_at = COALESCE(activated_at, $1) \
                     WHERE id = $2 AND status IN ('confirmed', 'active')",
                )
                .bind(&now)
                .bind(&user_id)
                .execute(&mut *tx)
                .await
                .map_err(map_sqlx)?
                .rows_affected();
                if affected != 1 {
                    return Err(DomainError::InvalidUserState.into());
                }

                // Personal tenant + owner membership, same transaction as the
                // wallet (see the SQLite arm for the race semantics).
                let tenant_name = user
                    .display_name
                    .clone()
                    .unwrap_or_else(|| user.email.clone());
                // ON CONFLICT DO NOTHING: a unique violation through a plain
                // INSERT would abort the PostgreSQL transaction (25P02) and
                // poison every later statement in it.
                let inserted = sqlx::query(
                    "INSERT INTO tenants (id, slug, name, status, plan, settings_json, created_at, updated_at) \
                     VALUES ($1, $2, $3, 'active', 'free', '{}', $4, $5) \
                     ON CONFLICT (id) DO NOTHING",
                )
                .bind(&personal_tenant)
                .bind(&personal_tenant)
                .bind(&tenant_name)
                .bind(&now)
                .bind(&now)
                .execute(&mut *tx)
                .await
                .map_err(map_sqlx)?
                .rows_affected();
                if inserted == 1 {
                    sqlx::query(
                        "INSERT INTO tenant_members (tenant_id, user_id, role, status, created_at) \
                         VALUES ($1, $2, 'owner', 'active', $3)",
                    )
                    .bind(&personal_tenant)
                    .bind(&user_id)
                    .bind(&now)
                    .execute(&mut *tx)
                    .await
                    .map_err(map_sqlx)?;
                }

                let insert_wallet = sqlx::query(
                    "INSERT INTO wallets (id, user_id, tenant_id, status, created_at) \
                     VALUES ($1, $2, $3, 'active', $4) \
                     ON CONFLICT (user_id) DO NOTHING",
                )
                .bind(&wallet_id)
                .bind(&user_id)
                .bind(&personal_tenant)
                .bind(&now)
                .execute(&mut *tx)
                .await;

                let rows = match insert_wallet {
                    Ok(result) => result.rows_affected(),
                    Err(err) => return Err(map_sqlx(err)),
                };
                let first = rows == 1;

                if !first {
                    tx.rollback().await.map_err(map_sqlx)?;
                    let wallet = self
                        .get_wallet_by_user_unscoped(&user_id)
                        .await?
                        .ok_or_else(|| DbError::Domain(DomainError::NotFound))?;
                    return Ok(ActivationResult {
                        user_id,
                        wallet_id: wallet.id,
                        tenant_id: wallet.tenant_id,
                        first_activation: false,
                    });
                }

                for asset in synthetic_assets {
                    sqlx::query(
                        "INSERT INTO wallet_balances (wallet_id, asset, available, reserved, locked, pending) \
                         VALUES ($1, $2, 0, 0, 0, 0)",
                    )
                    .bind(&wallet_id)
                    .bind(asset)
                    .execute(&mut *tx)
                    .await
                    .map_err(map_sqlx)?;
                }

                sqlx::query(
                    "INSERT INTO outbox_events (id, event_type, payload, created_at, published_at) \
                     VALUES ($1, 'user.activated', $2, $3, NULL)",
                )
                .bind(&event_id)
                .bind(&payload)
                .bind(&now)
                .execute(&mut *tx)
                .await
                .map_err(map_sqlx)?;

                tx.commit().await.map_err(map_sqlx)?;
            }
        }

        Ok(ActivationResult {
            user_id,
            wallet_id,
            tenant_id: personal_tenant,
            first_activation: true,
        })
    }

    /// Look up a user by id.
    pub async fn get_user_by_id(&self, id: &str) -> Result<Option<UserRow>, DbError> {
        const COLS: &str = "id, email, password_hash, display_name, status, role, created_at, confirmed_at, activated_at";
        match self {
            Database::Sqlite(pool) => {
                let row = sqlx::query(&format!("SELECT {COLS} FROM users WHERE id = ?"))
                    .bind(id)
                    .fetch_optional(pool)
                    .await
                    .map_err(map_sqlx)?;
                row.as_ref().map(user_from_sqlite).transpose()
            }
            Database::Postgres(pool) => {
                let row = sqlx::query(&format!("SELECT {COLS} FROM users WHERE id = $1"))
                    .bind(id)
                    .fetch_optional(pool)
                    .await
                    .map_err(map_sqlx)?;
                row.as_ref().map(user_from_pg).transpose()
            }
        }
    }

    /// Look up a user by email (login).
    pub async fn get_user_by_email(&self, email: &str) -> Result<Option<UserRow>, DbError> {
        const COLS: &str = "id, email, password_hash, display_name, status, role, created_at, confirmed_at, activated_at";
        let email = email.trim().to_lowercase();
        match self {
            Database::Sqlite(pool) => {
                let row = sqlx::query(&format!("SELECT {COLS} FROM users WHERE email = ?"))
                    .bind(&email)
                    .fetch_optional(pool)
                    .await
                    .map_err(map_sqlx)?;
                row.as_ref().map(user_from_sqlite).transpose()
            }
            Database::Postgres(pool) => {
                let row = sqlx::query(&format!("SELECT {COLS} FROM users WHERE email = $1"))
                    .bind(&email)
                    .fetch_optional(pool)
                    .await
                    .map_err(map_sqlx)?;
                row.as_ref().map(user_from_pg).transpose()
            }
        }
    }

    /// MFA state for a user: (totp_secret, totp_confirmed_at).
    pub async fn mfa_state(
        &self,
        user_id: &str,
    ) -> Result<(Option<String>, Option<String>), DbError> {
        match self {
            Database::Sqlite(pool) => {
                let row =
                    sqlx::query("SELECT totp_secret, totp_confirmed_at FROM users WHERE id = ?")
                        .bind(user_id)
                        .fetch_optional(pool)
                        .await
                        .map_err(map_sqlx)?;
                Ok(row
                    .map(|r| {
                        (
                            r.get::<Option<String>, _>("totp_secret"),
                            r.get::<Option<String>, _>("totp_confirmed_at"),
                        )
                    })
                    .unwrap_or_default())
            }
            Database::Postgres(pool) => {
                let row =
                    sqlx::query("SELECT totp_secret, totp_confirmed_at FROM users WHERE id = $1")
                        .bind(user_id)
                        .fetch_optional(pool)
                        .await
                        .map_err(map_sqlx)?;
                Ok(row
                    .map(|r| {
                        (
                            r.get::<Option<String>, _>("totp_secret"),
                            r.get::<Option<String>, _>("totp_confirmed_at"),
                        )
                    })
                    .unwrap_or_default())
            }
        }
    }

    /// Store a freshly generated (unconfirmed) TOTP secret, clearing any
    /// previous pending secret and confirmation.
    pub async fn save_mfa_secret(&self, user_id: &str, secret: &str) -> Result<(), DbError> {
        match self {
            Database::Sqlite(pool) => {
                sqlx::query(
                    "UPDATE users SET totp_secret = ?, totp_confirmed_at = NULL WHERE id = ?",
                )
                .bind(secret)
                .bind(user_id)
                .execute(pool)
                .await
                .map_err(map_sqlx)?;
            }
            Database::Postgres(pool) => {
                sqlx::query(
                    "UPDATE users SET totp_secret = $1, totp_confirmed_at = NULL WHERE id = $2",
                )
                .bind(secret)
                .bind(user_id)
                .execute(pool)
                .await
                .map_err(map_sqlx)?;
            }
        }
        Ok(())
    }

    /// Stamp `totp_confirmed_at` (enables MFA). Returns false when no
    /// unconfirmed secret is stored.
    pub async fn confirm_mfa(&self, user_id: &str) -> Result<bool, DbError> {
        let now = Utc::now().to_rfc3339();
        let affected = match self {
            Database::Sqlite(pool) => sqlx::query(
                "UPDATE users SET totp_confirmed_at = ? \
                     WHERE id = ? AND totp_secret IS NOT NULL AND totp_confirmed_at IS NULL",
            )
            .bind(&now)
            .bind(user_id)
            .execute(pool)
            .await
            .map_err(map_sqlx)?
            .rows_affected(),
            Database::Postgres(pool) => sqlx::query(
                "UPDATE users SET totp_confirmed_at = $1 \
                     WHERE id = $2 AND totp_secret IS NOT NULL AND totp_confirmed_at IS NULL",
            )
            .bind(&now)
            .bind(user_id)
            .execute(pool)
            .await
            .map_err(map_sqlx)?
            .rows_affected(),
        };
        Ok(affected == 1)
    }

    /// Disable MFA: clear secret and confirmation together.
    pub async fn disable_mfa(&self, user_id: &str) -> Result<(), DbError> {
        match self {
            Database::Sqlite(pool) => {
                sqlx::query(
                    "UPDATE users SET totp_secret = NULL, totp_confirmed_at = NULL WHERE id = ?",
                )
                .bind(user_id)
                .execute(pool)
                .await
                .map_err(map_sqlx)?;
            }
            Database::Postgres(pool) => {
                sqlx::query(
                    "UPDATE users SET totp_secret = NULL, totp_confirmed_at = NULL WHERE id = $1",
                )
                .bind(user_id)
                .execute(pool)
                .await
                .map_err(map_sqlx)?;
            }
        }
        Ok(())
    }

    /// Look up a wallet by its owner user id, scoped to a tenant. A wallet
    /// owned by another tenant reads as `None` (existence hidden).
    pub async fn get_wallet_by_user(
        &self,
        user_id: &str,
        tenant_id: &str,
    ) -> Result<Option<WalletRow>, DbError> {
        match self {
            Database::Sqlite(pool) => {
                let row = sqlx::query(
                    "SELECT id, user_id, tenant_id, status, created_at FROM wallets \
                     WHERE user_id = ? AND tenant_id = ?",
                )
                .bind(user_id)
                .bind(tenant_id)
                .fetch_optional(pool)
                .await
                .map_err(map_sqlx)?;
                row.as_ref().map(wallet_from_sqlite).transpose()
            }
            Database::Postgres(pool) => {
                let row = sqlx::query(
                    "SELECT id, user_id, tenant_id, status, created_at FROM wallets \
                     WHERE user_id = $1 AND tenant_id = $2",
                )
                .bind(user_id)
                .bind(tenant_id)
                .fetch_optional(pool)
                .await
                .map_err(map_sqlx)?;
                row.as_ref().map(wallet_from_pg).transpose()
            }
        }
    }

    /// Activation-internal read: the one wallet for a user regardless of
    /// tenant (used by the idempotent fast path and the race fallback —
    /// both run before/independently of tenant resolution).
    pub(crate) async fn get_wallet_by_user_unscoped(
        &self,
        user_id: &str,
    ) -> Result<Option<WalletRow>, DbError> {
        match self {
            Database::Sqlite(pool) => {
                let row = sqlx::query(
                    "SELECT id, user_id, tenant_id, status, created_at FROM wallets WHERE user_id = ?",
                )
                .bind(user_id)
                .fetch_optional(pool)
                .await
                .map_err(map_sqlx)?;
                row.as_ref().map(wallet_from_sqlite).transpose()
            }
            Database::Postgres(pool) => {
                let row = sqlx::query(
                    "SELECT id, user_id, tenant_id, status, created_at FROM wallets WHERE user_id = $1",
                )
                .bind(user_id)
                .fetch_optional(pool)
                .await
                .map_err(map_sqlx)?;
                row.as_ref().map(wallet_from_pg).transpose()
            }
        }
    }

    /// Look up a wallet by wallet id, scoped to a tenant (for object-level
    /// access checks). Another tenant's wallet reads as `None` → 404.
    pub async fn get_wallet_by_id(
        &self,
        wallet_id: &str,
        tenant_id: &str,
    ) -> Result<Option<WalletRow>, DbError> {
        match self {
            Database::Sqlite(pool) => {
                let row = sqlx::query(
                    "SELECT id, user_id, tenant_id, status, created_at FROM wallets \
                     WHERE id = ? AND tenant_id = ?",
                )
                .bind(wallet_id)
                .bind(tenant_id)
                .fetch_optional(pool)
                .await
                .map_err(map_sqlx)?;
                row.as_ref().map(wallet_from_sqlite).transpose()
            }
            Database::Postgres(pool) => {
                let row = sqlx::query(
                    "SELECT id, user_id, tenant_id, status, created_at FROM wallets \
                     WHERE id = $1 AND tenant_id = $2",
                )
                .bind(wallet_id)
                .bind(tenant_id)
                .fetch_optional(pool)
                .await
                .map_err(map_sqlx)?;
                row.as_ref().map(wallet_from_pg).transpose()
            }
        }
    }

    /// List users (platform admin surface — `users.role` is platform RBAC in
    /// increment 1; tenant-scoped member management is `tenancy.rs`
    /// `list_tenant_members` / `GET /tenants/{id}/members`, and the admin
    /// directory moves behind membership once the invite flow lands, 14-02).
    /// Limited page for the API.
    pub async fn list_users(&self, limit: i64) -> Result<Vec<UserRow>, DbError> {
        const COLS: &str = "id, email, password_hash, display_name, status, role, created_at, confirmed_at, activated_at";
        match self {
            Database::Sqlite(pool) => {
                let rows = sqlx::query(&format!(
                    "SELECT {COLS} FROM users ORDER BY created_at, id LIMIT ?"
                ))
                .bind(limit)
                .fetch_all(pool)
                .await
                .map_err(map_sqlx)?;
                rows.iter().map(user_from_sqlite).collect()
            }
            Database::Postgres(pool) => {
                let rows = sqlx::query(&format!(
                    "SELECT {COLS} FROM users ORDER BY created_at, id LIMIT $1"
                ))
                .bind(limit)
                .fetch_all(pool)
                .await
                .map_err(map_sqlx)?;
                rows.iter().map(user_from_pg).collect()
            }
        }
    }

    /// Freeze a user account (operator admin write). Idempotent: freezing an
    /// already-frozen user is a no-op success.
    pub async fn freeze_user(&self, user_id: &str) -> Result<(), DbError> {
        match self {
            Database::Sqlite(pool) => {
                sqlx::query(
                    "UPDATE users SET status = 'frozen' WHERE id = ? AND status != 'frozen'",
                )
                .bind(user_id)
                .execute(pool)
                .await
                .map_err(map_sqlx)?;
            }
            Database::Postgres(pool) => {
                sqlx::query(
                    "UPDATE users SET status = 'frozen' WHERE id = $1 AND status != 'frozen'",
                )
                .bind(user_id)
                .execute(pool)
                .await
                .map_err(map_sqlx)?;
            }
        }
        Ok(())
    }

    /// Issue a refresh token for an active user (login).
    pub async fn issue_refresh_token(
        &self,
        user_id: &str,
        family_id: Option<&str>,
    ) -> Result<(String, String), DbError> {
        let (raw, hash) = new_token();
        let family = family_id
            .map(str::to_string)
            .unwrap_or_else(|| Uuid::new_v4().to_string());
        let now = now_rfc3339();
        // 7-day refresh lifetime for the demo.
        let expires = expires_rfc3339(7 * 24 * 3600);

        match self {
            Database::Sqlite(pool) => {
                sqlx::query(
                    "INSERT INTO refresh_tokens (token_hash, user_id, family_id, expires_at, created_at) \
                     VALUES (?, ?, ?, ?, ?)",
                )
                .bind(&hash)
                .bind(user_id)
                .bind(&family)
                .bind(&expires)
                .bind(&now)
                .execute(pool)
                .await
                .map_err(map_sqlx)?;
            }
            Database::Postgres(pool) => {
                sqlx::query(
                    "INSERT INTO refresh_tokens (token_hash, user_id, family_id, expires_at, created_at) \
                     VALUES ($1, $2, $3, $4, $5)",
                )
                .bind(&hash)
                .bind(user_id)
                .bind(&family)
                .bind(&expires)
                .bind(&now)
                .execute(pool)
                .await
                .map_err(map_sqlx)?;
            }
        }
        Ok((raw, family))
    }

    /// Rotate a refresh token: revoke the presented token, issue a new one in
    /// the same family. Reuse of a revoked token revokes the whole family
    /// (refresh rotation reuse detection).
    pub async fn rotate_refresh_token(
        &self,
        raw_token: &str,
    ) -> Result<(String, String, String), DbError> {
        let token_hash = hash_token(raw_token);
        let now = now_rfc3339();

        let (user_id, family_id, revoked_at, expires_at) = match self {
            Database::Sqlite(pool) => {
                let row = sqlx::query(
                    "SELECT user_id, family_id, revoked_at, expires_at FROM refresh_tokens WHERE token_hash = ?",
                )
                .bind(&token_hash)
                .fetch_optional(pool)
                .await
                .map_err(map_sqlx)?
                .ok_or_else(|| DbError::Domain(DomainError::InvalidToken))?;
                (
                    row.get::<String, _>("user_id"),
                    row.get::<String, _>("family_id"),
                    row.get::<Option<String>, _>("revoked_at"),
                    row.get::<String, _>("expires_at"),
                )
            }
            Database::Postgres(pool) => {
                let row = sqlx::query(
                    "SELECT user_id, family_id, revoked_at, expires_at FROM refresh_tokens WHERE token_hash = $1",
                )
                .bind(&token_hash)
                .fetch_optional(pool)
                .await
                .map_err(map_sqlx)?
                .ok_or_else(|| DbError::Domain(DomainError::InvalidToken))?;
                (
                    row.get::<String, _>("user_id"),
                    row.get::<String, _>("family_id"),
                    row.get::<Option<String>, _>("revoked_at"),
                    row.get::<String, _>("expires_at"),
                )
            }
        };

        if revoked_at.is_some() || expires_at.as_str() < now.as_str() {
            // Reuse or expiry: revoke the entire family.
            self.revoke_refresh_family(&family_id).await?;
            return Err(DomainError::InvalidToken.into());
        }

        // Revoke presented token.
        match self {
            Database::Sqlite(pool) => {
                sqlx::query(
                    "UPDATE refresh_tokens SET revoked_at = ? WHERE token_hash = ? AND revoked_at IS NULL",
                )
                .bind(&now)
                .bind(&token_hash)
                .execute(pool)
                .await
                .map_err(map_sqlx)?;
            }
            Database::Postgres(pool) => {
                sqlx::query(
                    "UPDATE refresh_tokens SET revoked_at = $1 WHERE token_hash = $2 AND revoked_at IS NULL",
                )
                .bind(&now)
                .bind(&token_hash)
                .execute(pool)
                .await
                .map_err(map_sqlx)?;
            }
        }

        let (new_raw, new_family) = self.issue_refresh_token(&user_id, Some(&family_id)).await?;
        Ok((new_raw, user_id, new_family))
    }

    /// Revoke every refresh token in a family (reuse detection).
    pub async fn revoke_refresh_family(&self, family_id: &str) -> Result<(), DbError> {
        let now = now_rfc3339();
        match self {
            Database::Sqlite(pool) => {
                sqlx::query(
                    "UPDATE refresh_tokens SET revoked_at = ? WHERE family_id = ? AND revoked_at IS NULL",
                )
                .bind(&now)
                .bind(family_id)
                .execute(pool)
                .await
                .map_err(map_sqlx)?;
            }
            Database::Postgres(pool) => {
                sqlx::query(
                    "UPDATE refresh_tokens SET revoked_at = $1 WHERE family_id = $2 AND revoked_at IS NULL",
                )
                .bind(&now)
                .bind(family_id)
                .execute(pool)
                .await
                .map_err(map_sqlx)?;
            }
        }
        Ok(())
    }

    /// Load balances for one wallet (integer atomic units, synthetic assets).
    pub async fn get_wallet_balances(
        &self,
        wallet_id: &str,
    ) -> Result<Vec<(String, i64, i64, i64, i64)>, DbError> {
        let pick = |asset: String, available: i64, reserved: i64, locked: i64, pending: i64| {
            (asset, available, reserved, locked, pending)
        };
        match self {
            Database::Sqlite(pool) => {
                let rows = sqlx::query(
                    "SELECT asset, available, reserved, locked, pending FROM wallet_balances \
                     WHERE wallet_id = ? ORDER BY asset",
                )
                .bind(wallet_id)
                .fetch_all(pool)
                .await
                .map_err(map_sqlx)?;
                Ok(rows
                    .iter()
                    .map(|r| {
                        pick(
                            r.get("asset"),
                            r.get("available"),
                            r.get("reserved"),
                            r.get("locked"),
                            r.get("pending"),
                        )
                    })
                    .collect())
            }
            Database::Postgres(pool) => {
                let rows = sqlx::query(
                    "SELECT asset, available, reserved, locked, pending FROM wallet_balances \
                     WHERE wallet_id = $1 ORDER BY asset",
                )
                .bind(wallet_id)
                .fetch_all(pool)
                .await
                .map_err(map_sqlx)?;
                Ok(rows
                    .iter()
                    .map(|r| {
                        pick(
                            r.get("asset"),
                            r.get("available"),
                            r.get("reserved"),
                            r.get("locked"),
                            r.get("pending"),
                        )
                    })
                    .collect())
            }
        }
    }

    pub async fn debit_available(
        &self,
        wallet_id: &str,
        asset: &str,
        amount: i64,
    ) -> Result<bool, DbError> {
        if amount <= 0 {
            return Err(DomainError::InvalidConfig {
                field: "amount",
                reason: "must be positive".into(),
            }
            .into());
        }
        let affected = match self {
            Database::Sqlite(pool) => sqlx::query(
                "UPDATE wallet_balances SET available = available - ? \
                     WHERE wallet_id = ? AND asset = ? AND available >= ?",
            )
            .bind(amount)
            .bind(wallet_id)
            .bind(asset)
            .bind(amount)
            .execute(pool)
            .await
            .map_err(map_sqlx)?
            .rows_affected(),
            Database::Postgres(pool) => sqlx::query(
                "UPDATE wallet_balances SET available = available - $1 \
                     WHERE wallet_id = $2 AND asset = $3 AND available >= $1",
            )
            .bind(amount)
            .bind(wallet_id)
            .bind(asset)
            .execute(pool)
            .await
            .map_err(map_sqlx)?
            .rows_affected(),
        };
        Ok(affected == 1)
    }

    /// Credit `amount` atomic units to `available`.
    pub async fn credit_available(
        &self,
        wallet_id: &str,
        asset: &str,
        amount: i64,
    ) -> Result<(), DbError> {
        if amount <= 0 {
            return Err(DomainError::InvalidConfig {
                field: "amount",
                reason: "must be positive".into(),
            }
            .into());
        }
        match self {
            Database::Sqlite(pool) => {
                sqlx::query(
                    "UPDATE wallet_balances SET available = available + ? \
                     WHERE wallet_id = ? AND asset = ?",
                )
                .bind(amount)
                .bind(wallet_id)
                .bind(asset)
                .execute(pool)
                .await
                .map_err(map_sqlx)?;
            }
            Database::Postgres(pool) => {
                sqlx::query(
                    "UPDATE wallet_balances SET available = available + $1 \
                     WHERE wallet_id = $2 AND asset = $3",
                )
                .bind(amount)
                .bind(wallet_id)
                .bind(asset)
                .execute(pool)
                .await
                .map_err(map_sqlx)?;
            }
        }
        Ok(())
    }

    /// Insert a test/setup funding row when a balance row is missing
    /// (tests only — settlement owns real postings later).
    pub async fn ensure_balance_row(
        &self,
        wallet_id: &str,
        asset: &str,
        available: i64,
    ) -> Result<(), DbError> {
        match self {
            Database::Sqlite(pool) => {
                // Upsert: activation already inserts zero rows; tests need to
                // fund them (integer atomic units, synthetic assets only).
                sqlx::query(
                    "INSERT INTO wallet_balances (wallet_id, asset, available, reserved, locked, pending) \
                     VALUES (?, ?, ?, 0, 0, 0) \
                     ON CONFLICT (wallet_id, asset) DO UPDATE SET available = excluded.available",
                )
                .bind(wallet_id)
                .bind(asset)
                .bind(available)
                .execute(pool)
                .await
                .map_err(map_sqlx)?;
            }
            Database::Postgres(pool) => {
                sqlx::query(
                    "INSERT INTO wallet_balances (wallet_id, asset, available, reserved, locked, pending) \
                     VALUES ($1, $2, $3, 0, 0, 0) \
                     ON CONFLICT (wallet_id, asset) DO UPDATE SET available = excluded.available",
                )
                .bind(wallet_id)
                .bind(asset)
                .bind(available)
                .execute(pool)
                .await
                .map_err(map_sqlx)?;
            }
        }
        Ok(())
    }
}

fn user_from_sqlite(r: &sqlx::sqlite::SqliteRow) -> Result<UserRow, DbError> {
    use sqlx::Row;
    let status_raw: String = r.get("status");
    let role_raw: String = r.get("role");
    Ok(UserRow {
        id: r.get("id"),
        email: r.get("email"),
        password_hash: r.get("password_hash"),
        display_name: r.get("display_name"),
        status: UserStatus::parse(&status_raw)
            .ok_or_else(|| DbError::Domain(DomainError::InvalidUserState))?,
        role: Role::parse(&role_raw)
            .ok_or_else(|| DbError::Domain(DomainError::UnknownRole(role_raw)))?,
        created_at: r.get("created_at"),
        confirmed_at: r.get("confirmed_at"),
        activated_at: r.get("activated_at"),
    })
}

fn user_from_pg(r: &sqlx::postgres::PgRow) -> Result<UserRow, DbError> {
    use sqlx::Row;
    let status_raw: String = r.get("status");
    let role_raw: String = r.get("role");
    Ok(UserRow {
        id: r.get("id"),
        email: r.get("email"),
        password_hash: r.get("password_hash"),
        display_name: r.get("display_name"),
        status: UserStatus::parse(&status_raw)
            .ok_or_else(|| DbError::Domain(DomainError::InvalidUserState))?,
        role: Role::parse(&role_raw)
            .ok_or_else(|| DbError::Domain(DomainError::UnknownRole(role_raw)))?,
        created_at: r.get("created_at"),
        confirmed_at: r.get("confirmed_at"),
        activated_at: r.get("activated_at"),
    })
}

fn wallet_from_sqlite(r: &sqlx::sqlite::SqliteRow) -> Result<WalletRow, DbError> {
    use sqlx::Row;
    let status_raw: String = r.get("status");
    Ok(WalletRow {
        id: r.get("id"),
        user_id: r.get("user_id"),
        tenant_id: r.get("tenant_id"),
        status: WalletStatus::parse(&status_raw)
            .ok_or_else(|| DbError::Domain(DomainError::InvalidUserState))?,
        created_at: r.get("created_at"),
    })
}

fn wallet_from_pg(r: &sqlx::postgres::PgRow) -> Result<WalletRow, DbError> {
    use sqlx::Row;
    let status_raw: String = r.get("status");
    Ok(WalletRow {
        id: r.get("id"),
        user_id: r.get("user_id"),
        tenant_id: r.get("tenant_id"),
        status: WalletStatus::parse(&status_raw)
            .ok_or_else(|| DbError::Domain(DomainError::InvalidUserState))?,
        created_at: r.get("created_at"),
    })
}
