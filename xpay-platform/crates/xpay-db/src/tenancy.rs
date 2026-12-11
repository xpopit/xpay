//! Tenancy persistence (Phase 14, owner decision D10): tenants, memberships
//! and active-tenant resolution.
//!
//! Shared-schema model: users are global, membership joins them to tenants,
//! and every tenant-owned row carries `tenant_id`. The personal-tenant id
//! convention `t_{user_id}` is created by activation (and by the 0004
//! backfill) — [`Database::personal_tenant_id`] is the single place that
//! spelling lives.

use sqlx::Row;
use xpay_domain::DomainError;

use crate::{Database, DbError};

/// A tenant row.
#[derive(Debug, Clone)]
pub struct TenantRow {
    pub id: String,
    pub slug: String,
    pub name: String,
    /// `active` | `suspended`
    pub status: String,
    pub plan: String,
    pub settings_json: String,
    pub created_at: String,
    pub updated_at: String,
}

/// A membership row (`tenant_members`).
#[derive(Debug, Clone)]
pub struct MembershipRow {
    pub tenant_id: String,
    pub user_id: String,
    /// `owner` | `admin` | `member` (tenant-scoped; platform RBAC is `users.role`)
    pub role: String,
    /// `invited` | `active` | `suspended`
    pub status: String,
    pub created_at: String,
}

/// A custom-domain row (`tenant_domains`).
#[derive(Debug, Clone)]
pub struct TenantDomainRow {
    pub domain: String,
    pub tenant_id: String,
    pub verified_at: Option<String>,
    pub verification_token: String,
    pub created_at: String,
}

fn domain_from_sqlite(row: &sqlx::sqlite::SqliteRow) -> TenantDomainRow {
    TenantDomainRow {
        domain: row.get("domain"),
        tenant_id: row.get("tenant_id"),
        verified_at: row.get("verified_at"),
        verification_token: row.get("verification_token"),
        created_at: row.get("created_at"),
    }
}

fn domain_from_pg(row: &sqlx::postgres::PgRow) -> TenantDomainRow {
    TenantDomainRow {
        domain: row.get("domain"),
        tenant_id: row.get("tenant_id"),
        verified_at: row.get("verified_at"),
        verification_token: row.get("verification_token"),
        created_at: row.get("created_at"),
    }
}

/// An invite row (`tenant_invites`). `token_hash` is secret — the API
/// layer must never serialize it.
#[derive(Debug, Clone)]
pub struct InviteRow {
    pub id: String,
    pub tenant_id: String,
    pub email: String,
    pub role: String,
    pub token_hash: String,
    pub invited_by: String,
    pub status: String,
    pub expires_at: String,
    pub created_at: String,
    pub accepted_at: Option<String>,
    pub accepted_user_id: Option<String>,
}

const INVITE_COLS: &str = "id, tenant_id, email, role, token_hash, invited_by, status, \
                           expires_at, created_at, accepted_at, accepted_user_id";

fn invite_from_sqlite(row: &sqlx::sqlite::SqliteRow) -> InviteRow {
    InviteRow {
        id: row.get("id"),
        tenant_id: row.get("tenant_id"),
        email: row.get("email"),
        role: row.get("role"),
        token_hash: row.get("token_hash"),
        invited_by: row.get("invited_by"),
        status: row.get("status"),
        expires_at: row.get("expires_at"),
        created_at: row.get("created_at"),
        accepted_at: row.get("accepted_at"),
        accepted_user_id: row.get("accepted_user_id"),
    }
}

fn invite_from_pg(row: &sqlx::postgres::PgRow) -> InviteRow {
    InviteRow {
        id: row.get("id"),
        tenant_id: row.get("tenant_id"),
        email: row.get("email"),
        role: row.get("role"),
        token_hash: row.get("token_hash"),
        invited_by: row.get("invited_by"),
        status: row.get("status"),
        expires_at: row.get("expires_at"),
        created_at: row.get("created_at"),
        accepted_at: row.get("accepted_at"),
        accepted_user_id: row.get("accepted_user_id"),
    }
}

fn tenant_from_sqlite(row: &sqlx::sqlite::SqliteRow) -> TenantRow {
    TenantRow {
        id: row.get("id"),
        slug: row.get("slug"),
        name: row.get("name"),
        status: row.get("status"),
        plan: row.get("plan"),
        settings_json: row.get("settings_json"),
        created_at: row.get("created_at"),
        updated_at: row.get("updated_at"),
    }
}

fn tenant_from_pg(row: &sqlx::postgres::PgRow) -> TenantRow {
    TenantRow {
        id: row.get("id"),
        slug: row.get("slug"),
        name: row.get("name"),
        status: row.get("status"),
        plan: row.get("plan"),
        settings_json: row.get("settings_json"),
        created_at: row.get("created_at"),
        updated_at: row.get("updated_at"),
    }
}

fn membership_from_sqlite(row: &sqlx::sqlite::SqliteRow) -> MembershipRow {
    MembershipRow {
        tenant_id: row.get("tenant_id"),
        user_id: row.get("user_id"),
        role: row.get("role"),
        status: row.get("status"),
        created_at: row.get("created_at"),
    }
}

fn membership_from_pg(row: &sqlx::postgres::PgRow) -> MembershipRow {
    MembershipRow {
        tenant_id: row.get("tenant_id"),
        user_id: row.get("user_id"),
        role: row.get("role"),
        status: row.get("status"),
        created_at: row.get("created_at"),
    }
}

impl Database {
    /// Personal tenant id for a user — the convention activation and the
    /// 0004 backfill both write (`t_{user_id}`).
    pub fn personal_tenant_id(user_id: &str) -> String {
        format!("t_{user_id}")
    }

    /// Create a tenant and make `owner_user_id` its active owner in **one
    /// transaction** — a tenant never exists without its owner.
    pub async fn create_tenant(
        &self,
        tenant_id: &str,
        slug: &str,
        name: &str,
        owner_user_id: &str,
    ) -> Result<TenantRow, DbError> {
        let now = chrono::Utc::now().to_rfc3339();
        match self {
            Database::Sqlite(pool) => {
                let mut tx = pool.begin().await.map_err(map_err)?;
                sqlx::query(
                    "INSERT INTO tenants (id, slug, name, status, plan, settings_json, created_at, updated_at) \
                     VALUES (?, ?, ?, 'active', 'free', '{}', ?, ?)",
                )
                .bind(tenant_id)
                .bind(slug)
                .bind(name)
                .bind(&now)
                .bind(&now)
                .execute(&mut *tx)
                .await
                .map_err(map_err)?;
                sqlx::query(
                    "INSERT INTO tenant_members (tenant_id, user_id, role, status, created_at) \
                     VALUES (?, ?, 'owner', 'active', ?)",
                )
                .bind(tenant_id)
                .bind(owner_user_id)
                .bind(&now)
                .execute(&mut *tx)
                .await
                .map_err(map_err)?;
                tx.commit().await.map_err(map_err)?;
            }
            Database::Postgres(pool) => {
                let mut tx = pool.begin().await.map_err(map_err)?;
                sqlx::query(
                    "INSERT INTO tenants (id, slug, name, status, plan, settings_json, created_at, updated_at) \
                     VALUES ($1, $2, $3, 'active', 'free', '{}', $4, $5)",
                )
                .bind(tenant_id)
                .bind(slug)
                .bind(name)
                .bind(&now)
                .bind(&now)
                .execute(&mut *tx)
                .await
                .map_err(map_err)?;
                sqlx::query(
                    "INSERT INTO tenant_members (tenant_id, user_id, role, status, created_at) \
                     VALUES ($1, $2, 'owner', 'active', $3)",
                )
                .bind(tenant_id)
                .bind(owner_user_id)
                .bind(&now)
                .execute(&mut *tx)
                .await
                .map_err(map_err)?;
                tx.commit().await.map_err(map_err)?;
            }
        }
        self.get_tenant(tenant_id)
            .await?
            .ok_or_else(|| DbError::Domain(DomainError::NotFound))
    }

    /// Tenant row by id.
    pub async fn get_tenant(&self, tenant_id: &str) -> Result<Option<TenantRow>, DbError> {
        const COLS: &str = "id, slug, name, status, plan, settings_json, created_at, updated_at";
        match self {
            Database::Sqlite(pool) => {
                let row = sqlx::query(&format!("SELECT {COLS} FROM tenants WHERE id = ?"))
                    .bind(tenant_id)
                    .fetch_optional(pool)
                    .await
                    .map_err(map_err)?;
                Ok(row.as_ref().map(tenant_from_sqlite))
            }
            Database::Postgres(pool) => {
                let row = sqlx::query(&format!("SELECT {COLS} FROM tenants WHERE id = $1"))
                    .bind(tenant_id)
                    .fetch_optional(pool)
                    .await
                    .map_err(map_err)?;
                Ok(row.as_ref().map(tenant_from_pg))
            }
        }
    }

    /// Membership of one user in one tenant (any status).
    pub async fn get_membership(
        &self,
        tenant_id: &str,
        user_id: &str,
    ) -> Result<Option<MembershipRow>, DbError> {
        const COLS: &str = "tenant_id, user_id, role, status, created_at";
        match self {
            Database::Sqlite(pool) => {
                let row = sqlx::query(&format!(
                    "SELECT {COLS} FROM tenant_members WHERE tenant_id = ? AND user_id = ?"
                ))
                .bind(tenant_id)
                .bind(user_id)
                .fetch_optional(pool)
                .await
                .map_err(map_err)?;
                Ok(row.as_ref().map(membership_from_sqlite))
            }
            Database::Postgres(pool) => {
                let row = sqlx::query(&format!(
                    "SELECT {COLS} FROM tenant_members WHERE tenant_id = $1 AND user_id = $2"
                ))
                .bind(tenant_id)
                .bind(user_id)
                .fetch_optional(pool)
                .await
                .map_err(map_err)?;
                Ok(row.as_ref().map(membership_from_pg))
            }
        }
    }

    /// The user's default active tenant: their first active membership
    /// ordered by `(created_at, tenant_id)` — the personal tenant (created at
    /// activation) sorts before any later invite.
    pub async fn default_tenant_for_user(&self, user_id: &str) -> Result<Option<String>, DbError> {
        match self {
            Database::Sqlite(pool) => {
                let row = sqlx::query(
                    "SELECT tenant_id FROM tenant_members \
                     WHERE user_id = ? AND status = 'active' \
                     ORDER BY created_at, tenant_id LIMIT 1",
                )
                .bind(user_id)
                .fetch_optional(pool)
                .await
                .map_err(map_err)?;
                Ok(row.map(|r| r.get::<String, _>("tenant_id")))
            }
            Database::Postgres(pool) => {
                let row = sqlx::query(
                    "SELECT tenant_id FROM tenant_members \
                     WHERE user_id = $1 AND status = 'active' \
                     ORDER BY created_at, tenant_id LIMIT 1",
                )
                .bind(user_id)
                .fetch_optional(pool)
                .await
                .map_err(map_err)?;
                Ok(row.map(|r| r.get::<String, _>("tenant_id")))
            }
        }
    }

    /// All memberships of a user joined with their tenant rows, oldest
    /// membership first (`GET /tenants`).
    pub async fn list_memberships(
        &self,
        user_id: &str,
    ) -> Result<Vec<(MembershipRow, TenantRow)>, DbError> {
        const COLS: &str = "m.tenant_id, m.user_id, m.role, m.status, m.created_at, \
                            t.id AS t_id, t.slug, t.name, t.status AS t_status, t.plan, \
                            t.settings_json, t.created_at AS t_created_at, t.updated_at";
        match self {
            Database::Sqlite(pool) => {
                let rows = sqlx::query(&format!(
                    "SELECT {COLS} FROM tenant_members m \
                     JOIN tenants t ON t.id = m.tenant_id \
                     WHERE m.user_id = ? ORDER BY m.created_at, m.tenant_id"
                ))
                .bind(user_id)
                .fetch_all(pool)
                .await
                .map_err(map_err)?;
                Ok(rows
                    .iter()
                    .map(|row| {
                        (
                            membership_from_sqlite(row),
                            TenantRow {
                                id: row.get("t_id"),
                                slug: row.get("slug"),
                                name: row.get("name"),
                                status: row.get("t_status"),
                                plan: row.get("plan"),
                                settings_json: row.get("settings_json"),
                                created_at: row.get("t_created_at"),
                                updated_at: row.get("updated_at"),
                            },
                        )
                    })
                    .collect())
            }
            Database::Postgres(pool) => {
                let rows = sqlx::query(&format!(
                    "SELECT {COLS} FROM tenant_members m \
                     JOIN tenants t ON t.id = m.tenant_id \
                     WHERE m.user_id = $1 ORDER BY m.created_at, m.tenant_id"
                ))
                .bind(user_id)
                .fetch_all(pool)
                .await
                .map_err(map_err)?;
                Ok(rows
                    .iter()
                    .map(|row| {
                        (
                            membership_from_pg(row),
                            TenantRow {
                                id: row.get("t_id"),
                                slug: row.get("slug"),
                                name: row.get("name"),
                                status: row.get("t_status"),
                                plan: row.get("plan"),
                                settings_json: row.get("settings_json"),
                                created_at: row.get("t_created_at"),
                                updated_at: row.get("updated_at"),
                            },
                        )
                    })
                    .collect())
            }
        }
    }

    /// Members of a tenant with the member's email and display name
    /// (`GET /tenants/{id}/members`).
    pub async fn list_tenant_members(
        &self,
        tenant_id: &str,
    ) -> Result<Vec<(MembershipRow, String, Option<String>)>, DbError> {
        const COLS: &str = "m.tenant_id, m.user_id, m.role, m.status, m.created_at, \
                            u.email, u.display_name";
        match self {
            Database::Sqlite(pool) => {
                let rows = sqlx::query(&format!(
                    "SELECT {COLS} FROM tenant_members m \
                     JOIN users u ON u.id = m.user_id \
                     WHERE m.tenant_id = ? ORDER BY m.created_at, m.user_id"
                ))
                .bind(tenant_id)
                .fetch_all(pool)
                .await
                .map_err(map_err)?;
                Ok(rows
                    .iter()
                    .map(|row| {
                        (
                            membership_from_sqlite(row),
                            row.get::<String, _>("email"),
                            row.get::<Option<String>, _>("display_name"),
                        )
                    })
                    .collect())
            }
            Database::Postgres(pool) => {
                let rows = sqlx::query(&format!(
                    "SELECT {COLS} FROM tenant_members m \
                     JOIN users u ON u.id = m.user_id \
                     WHERE m.tenant_id = $1 ORDER BY m.created_at, m.user_id"
                ))
                .bind(tenant_id)
                .fetch_all(pool)
                .await
                .map_err(map_err)?;
                Ok(rows
                    .iter()
                    .map(|row| {
                        (
                            membership_from_pg(row),
                            row.get::<String, _>("email"),
                            row.get::<Option<String>, _>("display_name"),
                        )
                    })
                    .collect())
            }
        }
    }
    /// Add an existing active user to a tenant (14-04, direct add — no
    /// invite token until a delivery channel is decided). Errors:
    /// `InvalidConfig` for an unknown role, `InvalidUserState` when the
    /// target user is not active, unique-violation (mapped to conflict by
    /// the API) when the membership already exists.
    pub async fn add_member(
        &self,
        tenant_id: &str,
        user_id: &str,
        role: &str,
    ) -> Result<MembershipRow, DbError> {
        if !matches!(role, "owner" | "admin" | "member") {
            return Err(DomainError::InvalidConfig {
                field: "role",
                reason: format!("unknown tenant role {role}"),
            }
            .into());
        }
        // Target must be an active platform user.
        let target = self
            .get_user_by_id(user_id)
            .await?
            .ok_or_else(|| DbError::Domain(DomainError::NotFound))?;
        if !target.status.can_login() {
            return Err(DomainError::InvalidUserState.into());
        }
        let now = chrono::Utc::now().to_rfc3339();
        match self {
            Database::Sqlite(pool) => {
                sqlx::query(
                    "INSERT INTO tenant_members (tenant_id, user_id, role, status, created_at)                      VALUES (?, ?, ?, 'active', ?)",
                )
                .bind(tenant_id)
                .bind(user_id)
                .bind(role)
                .bind(&now)
                .execute(pool)
                .await
                .map_err(map_err)?;
            }
            Database::Postgres(pool) => {
                sqlx::query(
                    "INSERT INTO tenant_members (tenant_id, user_id, role, status, created_at)                      VALUES ($1, $2, $3, 'active', $4)",
                )
                .bind(tenant_id)
                .bind(user_id)
                .bind(role)
                .bind(&now)
                .execute(pool)
                .await
                .map_err(map_err)?;
            }
        }
        self.get_membership(tenant_id, user_id)
            .await?
            .ok_or_else(|| DbError::Domain(DomainError::NotFound))
    }

    /// Remove a membership. Refuses to remove the last `owner` (conflict);
    /// a missing membership is `NotFound`.
    pub async fn remove_member(&self, tenant_id: &str, user_id: &str) -> Result<(), DbError> {
        match self {
            Database::Sqlite(pool) => {
                let mut tx = pool.begin().await.map_err(map_err)?;
                let role = sqlx::query(
                    "SELECT role FROM tenant_members WHERE tenant_id = ? AND user_id = ?",
                )
                .bind(tenant_id)
                .bind(user_id)
                .fetch_optional(&mut *tx)
                .await
                .map_err(map_err)?
                .map(|r| r.get::<String, _>("role"));
                let Some(role) = role else {
                    return Err(DomainError::NotFound.into());
                };
                if role == "owner" {
                    let owners: i64 = sqlx::query_scalar(
                        "SELECT COUNT(*) FROM tenant_members WHERE tenant_id = ? AND role = 'owner'",
                    )
                    .bind(tenant_id)
                    .fetch_one(&mut *tx)
                    .await
                    .map_err(map_err)?;
                    if owners <= 1 {
                        return Err(DomainError::LastOwner.into());
                    }
                }
                sqlx::query("DELETE FROM tenant_members WHERE tenant_id = ? AND user_id = ?")
                    .bind(tenant_id)
                    .bind(user_id)
                    .execute(&mut *tx)
                    .await
                    .map_err(map_err)?;
                tx.commit().await.map_err(map_err)?;
            }
            Database::Postgres(pool) => {
                let mut tx = pool.begin().await.map_err(map_err)?;
                let role = sqlx::query(
                    "SELECT role FROM tenant_members WHERE tenant_id = $1 AND user_id = $2",
                )
                .bind(tenant_id)
                .bind(user_id)
                .fetch_optional(&mut *tx)
                .await
                .map_err(map_err)?
                .map(|r| r.get::<String, _>("role"));
                let Some(role) = role else {
                    return Err(DomainError::NotFound.into());
                };
                if role == "owner" {
                    let owners: i64 = sqlx::query_scalar(
                        "SELECT COUNT(*) FROM tenant_members WHERE tenant_id = $1 AND role = 'owner'",
                    )
                    .bind(tenant_id)
                    .fetch_one(&mut *tx)
                    .await
                    .map_err(map_err)?;
                    if owners <= 1 {
                        return Err(DomainError::LastOwner.into());
                    }
                }
                sqlx::query("DELETE FROM tenant_members WHERE tenant_id = $1 AND user_id = $2")
                    .bind(tenant_id)
                    .bind(user_id)
                    .execute(&mut *tx)
                    .await
                    .map_err(map_err)?;
                tx.commit().await.map_err(map_err)?;
            }
        }
        Ok(())
    }

    /// Claim a custom domain for a tenant (14-03). The domain is globally
    /// unique — a claim by another tenant is a unique violation (conflict
    /// at the API layer).
    pub async fn create_domain(
        &self,
        tenant_id: &str,
        domain: &str,
        verification_token: &str,
    ) -> Result<TenantDomainRow, DbError> {
        let now = chrono::Utc::now().to_rfc3339();
        match self {
            Database::Sqlite(pool) => {
                sqlx::query(
                    "INSERT INTO tenant_domains (domain, tenant_id, verified_at, verification_token, created_at) \
                     VALUES (?, ?, NULL, ?, ?)",
                )
                .bind(domain)
                .bind(tenant_id)
                .bind(verification_token)
                .bind(&now)
                .execute(pool)
                .await
                .map_err(map_err)?;
            }
            Database::Postgres(pool) => {
                sqlx::query(
                    "INSERT INTO tenant_domains (domain, tenant_id, verified_at, verification_token, created_at) \
                     VALUES ($1, $2, NULL, $3, $4)",
                )
                .bind(domain)
                .bind(tenant_id)
                .bind(verification_token)
                .bind(&now)
                .execute(pool)
                .await
                .map_err(map_err)?;
            }
        }
        self.get_domain(domain)
            .await?
            .ok_or_else(|| DbError::Domain(DomainError::NotFound))
    }

    /// One domain row by its (globally unique) domain name.
    pub async fn get_domain(&self, domain: &str) -> Result<Option<TenantDomainRow>, DbError> {
        const COLS: &str = "domain, tenant_id, verified_at, verification_token, created_at";
        match self {
            Database::Sqlite(pool) => {
                let row = sqlx::query(&format!(
                    "SELECT {COLS} FROM tenant_domains WHERE domain = ?"
                ))
                .bind(domain)
                .fetch_optional(pool)
                .await
                .map_err(map_err)?;
                Ok(row.as_ref().map(domain_from_sqlite))
            }
            Database::Postgres(pool) => {
                let row = sqlx::query(&format!(
                    "SELECT {COLS} FROM tenant_domains WHERE domain = $1"
                ))
                .bind(domain)
                .fetch_optional(pool)
                .await
                .map_err(map_err)?;
                Ok(row.as_ref().map(domain_from_pg))
            }
        }
    }

    /// All domains claimed by a tenant, oldest first.
    pub async fn list_domains(&self, tenant_id: &str) -> Result<Vec<TenantDomainRow>, DbError> {
        const COLS: &str = "domain, tenant_id, verified_at, verification_token, created_at";
        match self {
            Database::Sqlite(pool) => {
                let rows = sqlx::query(&format!(
                    "SELECT {COLS} FROM tenant_domains WHERE tenant_id = ? ORDER BY created_at, domain"
                ))
                .bind(tenant_id)
                .fetch_all(pool)
                .await
                .map_err(map_err)?;
                Ok(rows.iter().map(domain_from_sqlite).collect())
            }
            Database::Postgres(pool) => {
                let rows = sqlx::query(&format!(
                    "SELECT {COLS} FROM tenant_domains WHERE tenant_id = $1 ORDER BY created_at, domain"
                ))
                .bind(tenant_id)
                .fetch_all(pool)
                .await
                .map_err(map_err)?;
                Ok(rows.iter().map(domain_from_pg).collect())
            }
        }
    }

    /// Stamp `verified_at` (idempotent — keeps the first stamp) for a
    /// domain owned by the tenant. Returns false when the row is not the
    /// tenant's (existence hidden by the caller).
    pub async fn mark_domain_verified(
        &self,
        tenant_id: &str,
        domain: &str,
    ) -> Result<bool, DbError> {
        let now = chrono::Utc::now().to_rfc3339();
        let affected = match self {
            Database::Sqlite(pool) => sqlx::query(
                "UPDATE tenant_domains SET verified_at = COALESCE(verified_at, ?) \
                     WHERE domain = ? AND tenant_id = ?",
            )
            .bind(&now)
            .bind(domain)
            .bind(tenant_id)
            .execute(pool)
            .await
            .map_err(map_err)?
            .rows_affected(),
            Database::Postgres(pool) => sqlx::query(
                "UPDATE tenant_domains SET verified_at = COALESCE(verified_at, $1) \
                     WHERE domain = $2 AND tenant_id = $3",
            )
            .bind(&now)
            .bind(domain)
            .bind(tenant_id)
            .execute(pool)
            .await
            .map_err(map_err)?
            .rows_affected(),
        };
        Ok(affected == 1)
    }

    /// Remove a domain claim. `false` when it is not the tenant's row.
    pub async fn delete_domain(&self, tenant_id: &str, domain: &str) -> Result<bool, DbError> {
        let affected = match self {
            Database::Sqlite(pool) => {
                sqlx::query("DELETE FROM tenant_domains WHERE domain = ? AND tenant_id = ?")
                    .bind(domain)
                    .bind(tenant_id)
                    .execute(pool)
                    .await
                    .map_err(map_err)?
                    .rows_affected()
            }
            Database::Postgres(pool) => {
                sqlx::query("DELETE FROM tenant_domains WHERE domain = $1 AND tenant_id = $2")
                    .bind(domain)
                    .bind(tenant_id)
                    .execute(pool)
                    .await
                    .map_err(map_err)?
                    .rows_affected()
            }
        };
        Ok(affected == 1)
    }
    /// Create a pending invite. A second pending invite for the same
    /// (tenant, e-mail) hits the partial unique index → conflict.
    pub async fn create_invite(
        &self,
        tenant_id: &str,
        email: &str,
        role: &str,
        invited_by: &str,
        token_hash: &str,
        expires_at: &str,
    ) -> Result<InviteRow, DbError> {
        if !matches!(role, "owner" | "admin" | "member") {
            return Err(DomainError::InvalidConfig {
                field: "role",
                reason: format!("unknown tenant role {role}"),
            }
            .into());
        }
        let id = uuid::Uuid::new_v4().to_string();
        let now = chrono::Utc::now().to_rfc3339();
        let email_norm = email.trim().to_lowercase();
        match self {
            Database::Sqlite(pool) => {
                sqlx::query(
                    "INSERT INTO tenant_invites (id, tenant_id, email, role, token_hash, invited_by, status, expires_at, created_at) \
                     VALUES (?, ?, ?, ?, ?, ?, 'pending', ?, ?)",
                )
                .bind(&id)
                .bind(tenant_id)
                .bind(&email_norm)
                .bind(role)
                .bind(token_hash)
                .bind(invited_by)
                .bind(expires_at)
                .bind(&now)
                .execute(pool)
                .await
                .map_err(map_err)?;
            }
            Database::Postgres(pool) => {
                sqlx::query(
                    "INSERT INTO tenant_invites (id, tenant_id, email, role, token_hash, invited_by, status, expires_at, created_at) \
                     VALUES ($1, $2, $3, $4, $5, $6, 'pending', $7, $8)",
                )
                .bind(&id)
                .bind(tenant_id)
                .bind(&email_norm)
                .bind(role)
                .bind(token_hash)
                .bind(invited_by)
                .bind(expires_at)
                .bind(&now)
                .execute(pool)
                .await
                .map_err(map_err)?;
            }
        }
        self.get_invite(&id)
            .await?
            .ok_or_else(|| DbError::Domain(DomainError::NotFound))
    }

    /// One invite by id (tenant-scoped).
    pub async fn get_invite(&self, id: &str) -> Result<Option<InviteRow>, DbError> {
        match self {
            Database::Sqlite(pool) => {
                let row = sqlx::query(&format!(
                    "SELECT {INVITE_COLS} FROM tenant_invites WHERE id = ?"
                ))
                .bind(id)
                .fetch_optional(pool)
                .await
                .map_err(map_err)?;
                Ok(row.as_ref().map(invite_from_sqlite))
            }
            Database::Postgres(pool) => {
                let row = sqlx::query(&format!(
                    "SELECT {INVITE_COLS} FROM tenant_invites WHERE id = $1"
                ))
                .bind(id)
                .fetch_optional(pool)
                .await
                .map_err(map_err)?;
                Ok(row.as_ref().map(invite_from_pg))
            }
        }
    }

    /// One invite by token hash (the accept path).
    pub async fn get_invite_by_token_hash(
        &self,
        token_hash: &str,
    ) -> Result<Option<InviteRow>, DbError> {
        match self {
            Database::Sqlite(pool) => {
                let row = sqlx::query(&format!(
                    "SELECT {INVITE_COLS} FROM tenant_invites WHERE token_hash = ?"
                ))
                .bind(token_hash)
                .fetch_optional(pool)
                .await
                .map_err(map_err)?;
                Ok(row.as_ref().map(invite_from_sqlite))
            }
            Database::Postgres(pool) => {
                let row = sqlx::query(&format!(
                    "SELECT {INVITE_COLS} FROM tenant_invites WHERE token_hash = $1"
                ))
                .bind(token_hash)
                .fetch_optional(pool)
                .await
                .map_err(map_err)?;
                Ok(row.as_ref().map(invite_from_pg))
            }
        }
    }

    /// All invites of a tenant, newest first.
    pub async fn list_invites(&self, tenant_id: &str) -> Result<Vec<InviteRow>, DbError> {
        match self {
            Database::Sqlite(pool) => {
                let rows = sqlx::query(&format!(
                    "SELECT {INVITE_COLS} FROM tenant_invites WHERE tenant_id = ? \
                     ORDER BY created_at DESC, id"
                ))
                .bind(tenant_id)
                .fetch_all(pool)
                .await
                .map_err(map_err)?;
                Ok(rows.iter().map(invite_from_sqlite).collect())
            }
            Database::Postgres(pool) => {
                let rows = sqlx::query(&format!(
                    "SELECT {INVITE_COLS} FROM tenant_invites WHERE tenant_id = $1 \
                     ORDER BY created_at DESC, id"
                ))
                .bind(tenant_id)
                .fetch_all(pool)
                .await
                .map_err(map_err)?;
                Ok(rows.iter().map(invite_from_pg).collect())
            }
        }
    }

    /// Flip a pending invite to `revoked`, then re-read tenant-scoped:
    /// `None` = not this tenant's row; terminal rows come back unchanged
    /// (idempotent revoke decided by the API layer).
    pub async fn revoke_invite(
        &self,
        tenant_id: &str,
        id: &str,
    ) -> Result<Option<InviteRow>, DbError> {
        match self {
            Database::Sqlite(pool) => {
                let _ = sqlx::query(
                    "UPDATE tenant_invites SET status = 'revoked' \
                     WHERE id = ? AND tenant_id = ? AND status = 'pending'",
                )
                .bind(id)
                .bind(tenant_id)
                .execute(pool)
                .await
                .map_err(map_err)?;
                let row = sqlx::query(&format!(
                    "SELECT {INVITE_COLS} FROM tenant_invites WHERE id = ? AND tenant_id = ?"
                ))
                .bind(id)
                .bind(tenant_id)
                .fetch_optional(pool)
                .await
                .map_err(map_err)?;
                Ok(row.as_ref().map(invite_from_sqlite))
            }
            Database::Postgres(pool) => {
                let _ = sqlx::query(
                    "UPDATE tenant_invites SET status = 'revoked' \
                     WHERE id = $1 AND tenant_id = $2 AND status = 'pending'",
                )
                .bind(id)
                .bind(tenant_id)
                .execute(pool)
                .await
                .map_err(map_err)?;
                let row = sqlx::query(&format!(
                    "SELECT {INVITE_COLS} FROM tenant_invites WHERE id = $1 AND tenant_id = $2"
                ))
                .bind(id)
                .bind(tenant_id)
                .fetch_optional(pool)
                .await
                .map_err(map_err)?;
                Ok(row.as_ref().map(invite_from_pg))
            }
        }
    }

    /// Redeem an invite inside one transaction: validate + flip
    /// `pending → accepted` (guarded, race-safe) + insert the membership.
    /// Failures map to `InvalidToken` (unknown/revoked/expired/e-mail
    /// mismatch — one message, no oracle) or `InvalidUserState` (already
    /// accepted → 409); a pre-existing membership surfaces as the unique
    /// violation on `tenant_members` → 409.
    pub async fn accept_invite(
        &self,
        token_hash: &str,
        user_id: &str,
        user_email: &str,
    ) -> Result<InviteRow, DbError> {
        let now = chrono::Utc::now().to_rfc3339();
        let invite = self
            .get_invite_by_token_hash(token_hash)
            .await?
            .ok_or_else(|| DbError::Domain(DomainError::InvalidToken))?;
        match invite.status.as_str() {
            "pending" => {}
            "accepted" => return Err(DomainError::InvalidUserState.into()),
            _ => return Err(DomainError::InvalidToken.into()),
        }
        if invite.expires_at.as_str() < now.as_str() {
            return Err(DomainError::InvalidToken.into());
        }
        if invite.email.to_lowercase() != user_email.trim().to_lowercase() {
            return Err(DomainError::InvalidToken.into());
        }
        match self {
            Database::Sqlite(pool) => {
                let mut tx = pool.begin().await.map_err(map_err)?;
                let flipped = sqlx::query(
                    "UPDATE tenant_invites SET status = 'accepted', accepted_at = ?, accepted_user_id = ? \
                     WHERE id = ? AND status = 'pending'",
                )
                .bind(&now)
                .bind(user_id)
                .bind(&invite.id)
                .execute(&mut *tx)
                .await
                .map_err(map_err)?
                .rows_affected();
                if flipped != 1 {
                    return Err(DomainError::InvalidToken.into());
                }
                sqlx::query(
                    "INSERT INTO tenant_members (tenant_id, user_id, role, status, created_at) \
                     VALUES (?, ?, ?, 'active', ?)",
                )
                .bind(&invite.tenant_id)
                .bind(user_id)
                .bind(&invite.role)
                .bind(&now)
                .execute(&mut *tx)
                .await
                .map_err(map_err)?;
                tx.commit().await.map_err(map_err)?;
            }
            Database::Postgres(pool) => {
                let mut tx = pool.begin().await.map_err(map_err)?;
                let flipped = sqlx::query(
                    "UPDATE tenant_invites SET status = 'accepted', accepted_at = $1, accepted_user_id = $2 \
                     WHERE id = $3 AND status = 'pending'",
                )
                .bind(&now)
                .bind(user_id)
                .bind(&invite.id)
                .execute(&mut *tx)
                .await
                .map_err(map_err)?
                .rows_affected();
                if flipped != 1 {
                    return Err(DomainError::InvalidToken.into());
                }
                sqlx::query(
                    "INSERT INTO tenant_members (tenant_id, user_id, role, status, created_at) \
                     VALUES ($1, $2, $3, 'active', $4)",
                )
                .bind(&invite.tenant_id)
                .bind(user_id)
                .bind(&invite.role)
                .bind(&now)
                .execute(&mut *tx)
                .await
                .map_err(map_err)?;
                tx.commit().await.map_err(map_err)?;
            }
        }
        self.get_invite(&invite.id)
            .await?
            .ok_or_else(|| DbError::Domain(DomainError::NotFound))
    }
}

fn map_err(err: sqlx::Error) -> DbError {
    DbError::Sqlx(err)
}
