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
}

fn map_err(err: sqlx::Error) -> DbError {
    DbError::Sqlx(err)
}
