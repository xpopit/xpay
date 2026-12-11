//! KYC/risk persistence (Phase 03 slice 4): the review queue, audited
//! decisions, and freeze/recovery with maker-checker evidence.
//!
//! **Test-data only while D06 is open** (03-01-PLAN): no identity documents
//! are stored or verified — `kyc_status` is a workflow state and every
//! important transition lands in `risk_events` with actor + reason.

use chrono::Utc;
use sqlx::Row;
use uuid::Uuid;
use xpay_domain::DomainError;

use crate::{Database, DbError};

/// One audited status change (maker-checker record).
#[derive(Debug, Clone)]
pub struct RiskEventRow {
    pub id: String,
    pub tenant_id: String,
    pub user_id: String,
    pub action: String,
    pub from_status: Option<String>,
    pub to_status: Option<String>,
    pub reason: String,
    pub actor_user_id: String,
    pub created_at: String,
}

const EVENT_COLS: &str = "id, tenant_id, user_id, action, from_status, to_status, \
                          reason, actor_user_id, created_at";

fn event_from_sqlite(r: &sqlx::sqlite::SqliteRow) -> RiskEventRow {
    RiskEventRow {
        id: r.get("id"),
        tenant_id: r.get("tenant_id"),
        user_id: r.get("user_id"),
        action: r.get("action"),
        from_status: r.get("from_status"),
        to_status: r.get("to_status"),
        reason: r.get("reason"),
        actor_user_id: r.get("actor_user_id"),
        created_at: r.get("created_at"),
    }
}

fn event_from_pg(r: &sqlx::postgres::PgRow) -> RiskEventRow {
    RiskEventRow {
        id: r.get("id"),
        tenant_id: r.get("tenant_id"),
        user_id: r.get("user_id"),
        action: r.get("action"),
        from_status: r.get("from_status"),
        to_status: r.get("to_status"),
        reason: r.get("reason"),
        actor_user_id: r.get("actor_user_id"),
        created_at: r.get("created_at"),
    }
}

/// One row of the KYC review queue (member of the active tenant).
#[derive(Debug, Clone)]
pub struct KycQueueRow {
    pub user_id: String,
    pub email: String,
    pub display_name: Option<String>,
    pub kyc_status: String,
    pub created_at: String,
}

fn queue_from_sqlite(r: &sqlx::sqlite::SqliteRow) -> KycQueueRow {
    KycQueueRow {
        user_id: r.get("user_id"),
        email: r.get("email"),
        display_name: r.get("display_name"),
        kyc_status: r.get("kyc_status"),
        created_at: r.get("created_at"),
    }
}

fn queue_from_pg(r: &sqlx::postgres::PgRow) -> KycQueueRow {
    KycQueueRow {
        user_id: r.get("user_id"),
        email: r.get("email"),
        display_name: r.get("display_name"),
        kyc_status: r.get("kyc_status"),
        created_at: r.get("created_at"),
    }
}

// Eight event columns + the transaction: a struct wrapper would trade nine
// readable parameters for an equally long field list.
#[allow(clippy::too_many_arguments)]
async fn insert_event(
    tx: &mut sqlx::Transaction<'_, sqlx::Sqlite>,
    tenant_id: &str,
    user_id: &str,
    action: &str,
    from_status: Option<&str>,
    to_status: Option<&str>,
    reason: &str,
    actor: &str,
    now: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO risk_events (id, tenant_id, user_id, action, from_status, to_status, reason, actor_user_id, created_at) \
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(Uuid::new_v4().to_string())
    .bind(tenant_id)
    .bind(user_id)
    .bind(action)
    .bind(from_status)
    .bind(to_status)
    .bind(reason)
    .bind(actor)
    .bind(now)
    .execute(&mut **tx)
    .await?;
    Ok(())
}

#[allow(clippy::too_many_arguments)]
async fn insert_event_pg(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    tenant_id: &str,
    user_id: &str,
    action: &str,
    from_status: Option<&str>,
    to_status: Option<&str>,
    reason: &str,
    actor: &str,
    now: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO risk_events (id, tenant_id, user_id, action, from_status, to_status, reason, actor_user_id, created_at) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)",
    )
    .bind(Uuid::new_v4().to_string())
    .bind(tenant_id)
    .bind(user_id)
    .bind(action)
    .bind(from_status)
    .bind(to_status)
    .bind(reason)
    .bind(actor)
    .bind(now)
    .execute(&mut **tx)
    .await?;
    Ok(())
}

impl Database {
    /// Current KYC workflow state for a user (`None` when unknown).
    pub async fn kyc_status(&self, user_id: &str) -> Result<Option<String>, DbError> {
        match self {
            Database::Sqlite(pool) => {
                let v =
                    sqlx::query_scalar::<_, String>("SELECT kyc_status FROM users WHERE id = ?")
                        .bind(user_id)
                        .fetch_optional(pool)
                        .await
                        .map_err(map_err)?;
                Ok(v)
            }
            Database::Postgres(pool) => {
                let v =
                    sqlx::query_scalar::<_, String>("SELECT kyc_status FROM users WHERE id = $1")
                        .bind(user_id)
                        .fetch_optional(pool)
                        .await
                        .map_err(map_err)?;
                Ok(v)
            }
        }
    }

    /// Self-service submission: `unsubmitted|rejected → pending`, with an
    /// audit row. Returns false when the current state forbids it (e.g.
    /// already pending/approved).
    pub async fn submit_kyc(&self, tenant_id: &str, user_id: &str) -> Result<bool, DbError> {
        let now = Utc::now().to_rfc3339();
        match self {
            Database::Sqlite(pool) => {
                let mut tx = pool.begin().await.map_err(map_err)?;
                let prev =
                    sqlx::query_scalar::<_, String>("SELECT kyc_status FROM users WHERE id = ?")
                        .bind(user_id)
                        .fetch_optional(&mut *tx)
                        .await
                        .map_err(map_err)?;
                let Some(prev) = prev else {
                    return Err(DomainError::NotFound.into());
                };
                if prev != "unsubmitted" && prev != "rejected" {
                    return Ok(false);
                }
                let affected = sqlx::query(
                    "UPDATE users SET kyc_status = 'pending' WHERE id = ? AND kyc_status IN ('unsubmitted', 'rejected')",
                )
                .bind(user_id)
                .execute(&mut *tx)
                .await
                .map_err(map_err)?
                .rows_affected();
                if affected != 1 {
                    return Ok(false);
                }
                insert_event(
                    &mut tx,
                    tenant_id,
                    user_id,
                    "kyc_submit",
                    Some(&prev),
                    Some("pending"),
                    "submitted by account holder (test data only — D06 open)",
                    user_id,
                    &now,
                )
                .await
                .map_err(map_err)?;
                tx.commit().await.map_err(map_err)?;
                Ok(true)
            }
            Database::Postgres(pool) => {
                let mut tx = pool.begin().await.map_err(map_err)?;
                let prev =
                    sqlx::query_scalar::<_, String>("SELECT kyc_status FROM users WHERE id = $1")
                        .bind(user_id)
                        .fetch_optional(&mut *tx)
                        .await
                        .map_err(map_err)?;
                let Some(prev) = prev else {
                    return Err(DomainError::NotFound.into());
                };
                if prev != "unsubmitted" && prev != "rejected" {
                    return Ok(false);
                }
                let affected = sqlx::query(
                    "UPDATE users SET kyc_status = 'pending' WHERE id = $1 AND kyc_status IN ('unsubmitted', 'rejected')",
                )
                .bind(user_id)
                .execute(&mut *tx)
                .await
                .map_err(map_err)?
                .rows_affected();
                if affected != 1 {
                    return Ok(false);
                }
                insert_event_pg(
                    &mut tx,
                    tenant_id,
                    user_id,
                    "kyc_submit",
                    Some(&prev),
                    Some("pending"),
                    "submitted by account holder (test data only — D06 open)",
                    user_id,
                    &now,
                )
                .await
                .map_err(map_err)?;
                tx.commit().await.map_err(map_err)?;
                Ok(true)
            }
        }
    }

    /// Operator decision on a pending review: `pending → approved|rejected`
    /// with a mandatory reason and an audit row. False when not pending.
    pub async fn set_kyc_decision(
        &self,
        tenant_id: &str,
        user_id: &str,
        decision: &str,
        reason: &str,
        actor: &str,
    ) -> Result<bool, DbError> {
        if !matches!(decision, "approved" | "rejected") {
            return Err(DomainError::InvalidConfig {
                field: "decision",
                reason: format!("unknown decision {decision}"),
            }
            .into());
        }
        let now = Utc::now().to_rfc3339();
        match self {
            Database::Sqlite(pool) => {
                let mut tx = pool.begin().await.map_err(map_err)?;
                let affected = sqlx::query(
                    "UPDATE users SET kyc_status = ? WHERE id = ? AND kyc_status = 'pending'",
                )
                .bind(decision)
                .bind(user_id)
                .execute(&mut *tx)
                .await
                .map_err(map_err)?
                .rows_affected();
                if affected != 1 {
                    return Ok(false);
                }
                insert_event(
                    &mut tx,
                    tenant_id,
                    user_id,
                    "kyc_decision",
                    Some("pending"),
                    Some(decision),
                    reason,
                    actor,
                    &now,
                )
                .await
                .map_err(map_err)?;
                tx.commit().await.map_err(map_err)?;
                Ok(true)
            }
            Database::Postgres(pool) => {
                let mut tx = pool.begin().await.map_err(map_err)?;
                let affected = sqlx::query(
                    "UPDATE users SET kyc_status = $1 WHERE id = $2 AND kyc_status = 'pending'",
                )
                .bind(decision)
                .bind(user_id)
                .execute(&mut *tx)
                .await
                .map_err(map_err)?
                .rows_affected();
                if affected != 1 {
                    return Ok(false);
                }
                insert_event_pg(
                    &mut tx,
                    tenant_id,
                    user_id,
                    "kyc_decision",
                    Some("pending"),
                    Some(decision),
                    reason,
                    actor,
                    &now,
                )
                .await
                .map_err(map_err)?;
                tx.commit().await.map_err(map_err)?;
                Ok(true)
            }
        }
    }

    /// Pending reviews for the active tenant's members (the risk queue).
    pub async fn kyc_queue(
        &self,
        tenant_id: &str,
        limit: i64,
    ) -> Result<Vec<KycQueueRow>, DbError> {
        const COLS: &str = "u.id AS user_id, u.email, u.display_name, u.kyc_status, u.created_at";
        match self {
            Database::Sqlite(pool) => {
                let rows = sqlx::query(&format!(
                    "SELECT {COLS} FROM users u \
                     JOIN tenant_members m ON m.user_id = u.id \
                     WHERE m.tenant_id = ? AND m.status = 'active' AND u.kyc_status = 'pending' \
                     ORDER BY u.created_at, u.id LIMIT ?"
                ))
                .bind(tenant_id)
                .bind(limit)
                .fetch_all(pool)
                .await
                .map_err(map_err)?;
                Ok(rows.iter().map(queue_from_sqlite).collect())
            }
            Database::Postgres(pool) => {
                let rows = sqlx::query(&format!(
                    "SELECT {COLS} FROM users u \
                     JOIN tenant_members m ON m.user_id = u.id \
                     WHERE m.tenant_id = $1 AND m.status = 'active' AND u.kyc_status = 'pending' \
                     ORDER BY u.created_at, u.id LIMIT $2"
                ))
                .bind(tenant_id)
                .bind(limit)
                .fetch_all(pool)
                .await
                .map_err(map_err)?;
                Ok(rows.iter().map(queue_from_pg).collect())
            }
        }
    }

    /// Audited freeze: target must be an active member of the tenant,
    /// must not already be frozen, must not be the actor themselves; the
    /// reason is recorded with the previous status.
    pub async fn freeze_user_risk(
        &self,
        tenant_id: &str,
        user_id: &str,
        actor: &str,
        reason: &str,
    ) -> Result<(), DbError> {
        if reason.trim().is_empty() {
            return Err(DomainError::InvalidConfig {
                field: "reason",
                reason: "must not be empty".into(),
            }
            .into());
        }
        if actor == user_id {
            return Err(DomainError::InvalidConfig {
                field: "user_id",
                reason: "cannot freeze yourself".into(),
            }
            .into());
        }
        let now = Utc::now().to_rfc3339();
        match self {
            Database::Sqlite(pool) => {
                let mut tx = pool.begin().await.map_err(map_err)?;
                let member = sqlx::query_scalar::<_, i64>(
                    "SELECT COUNT(*) FROM tenant_members WHERE tenant_id = ? AND user_id = ? AND status = 'active'",
                )
                .bind(tenant_id)
                .bind(user_id)
                .fetch_one(&mut *tx)
                .await
                .map_err(map_err)?;
                if member != 1 {
                    return Err(DomainError::NotFound.into());
                }
                let prev = sqlx::query_scalar::<_, String>("SELECT status FROM users WHERE id = ?")
                    .bind(user_id)
                    .fetch_optional(&mut *tx)
                    .await
                    .map_err(map_err)?;
                let Some(prev) = prev else {
                    return Err(DomainError::NotFound.into());
                };
                if prev == "frozen" {
                    return Err(DomainError::InvalidUserState.into());
                }
                let affected = sqlx::query(
                    "UPDATE users SET status = 'frozen' WHERE id = ? AND status != 'frozen'",
                )
                .bind(user_id)
                .execute(&mut *tx)
                .await
                .map_err(map_err)?
                .rows_affected();
                if affected != 1 {
                    return Err(DomainError::InvalidUserState.into());
                }
                insert_event(
                    &mut tx,
                    tenant_id,
                    user_id,
                    "freeze",
                    Some(&prev),
                    Some("frozen"),
                    reason,
                    actor,
                    &now,
                )
                .await
                .map_err(map_err)?;
                tx.commit().await.map_err(map_err)?;
                Ok(())
            }
            Database::Postgres(pool) => {
                let mut tx = pool.begin().await.map_err(map_err)?;
                let member = sqlx::query_scalar::<_, i64>(
                    "SELECT COUNT(*) FROM tenant_members WHERE tenant_id = $1 AND user_id = $2 AND status = 'active'",
                )
                .bind(tenant_id)
                .bind(user_id)
                .fetch_one(&mut *tx)
                .await
                .map_err(map_err)?;
                if member != 1 {
                    return Err(DomainError::NotFound.into());
                }
                let prev =
                    sqlx::query_scalar::<_, String>("SELECT status FROM users WHERE id = $1")
                        .bind(user_id)
                        .fetch_optional(&mut *tx)
                        .await
                        .map_err(map_err)?;
                let Some(prev) = prev else {
                    return Err(DomainError::NotFound.into());
                };
                if prev == "frozen" {
                    return Err(DomainError::InvalidUserState.into());
                }
                let affected = sqlx::query(
                    "UPDATE users SET status = 'frozen' WHERE id = $1 AND status != 'frozen'",
                )
                .bind(user_id)
                .execute(&mut *tx)
                .await
                .map_err(map_err)?
                .rows_affected();
                if affected != 1 {
                    return Err(DomainError::InvalidUserState.into());
                }
                insert_event_pg(
                    &mut tx,
                    tenant_id,
                    user_id,
                    "freeze",
                    Some(&prev),
                    Some("frozen"),
                    reason,
                    actor,
                    &now,
                )
                .await
                .map_err(map_err)?;
                tx.commit().await.map_err(map_err)?;
                Ok(())
            }
        }
    }

    /// Audited recovery: **maker-checker** — the unfreezing operator must
    /// differ from the operator who froze (last freeze event in this
    /// tenant); the previous status is restored from that event.
    pub async fn unfreeze_user_risk(
        &self,
        tenant_id: &str,
        user_id: &str,
        actor: &str,
        reason: &str,
    ) -> Result<(), DbError> {
        if reason.trim().is_empty() {
            return Err(DomainError::InvalidConfig {
                field: "reason",
                reason: "must not be empty".into(),
            }
            .into());
        }
        let now = Utc::now().to_rfc3339();
        match self {
            Database::Sqlite(pool) => {
                let mut tx = pool.begin().await.map_err(map_err)?;
                let member = sqlx::query_scalar::<_, i64>(
                    "SELECT COUNT(*) FROM tenant_members WHERE tenant_id = ? AND user_id = ? AND status = 'active'",
                )
                .bind(tenant_id)
                .bind(user_id)
                .fetch_one(&mut *tx)
                .await
                .map_err(map_err)?;
                if member != 1 {
                    return Err(DomainError::NotFound.into());
                }
                let status =
                    sqlx::query_scalar::<_, String>("SELECT status FROM users WHERE id = ?")
                        .bind(user_id)
                        .fetch_optional(&mut *tx)
                        .await
                        .map_err(map_err)?;
                let Some(status) = status else {
                    return Err(DomainError::NotFound.into());
                };
                if status != "frozen" {
                    return Err(DomainError::InvalidUserState.into());
                }
                // Maker-checker: who froze them here, and to what state?
                let freeze = sqlx::query(
                    "SELECT actor_user_id, from_status FROM risk_events \
                     WHERE tenant_id = ? AND user_id = ? AND action = 'freeze' \
                     ORDER BY created_at DESC, id DESC LIMIT 1",
                )
                .bind(tenant_id)
                .bind(user_id)
                .fetch_optional(&mut *tx)
                .await
                .map_err(map_err)?;
                if let Some(row) = &freeze {
                    let freezer: String = row.get("actor_user_id");
                    if freezer == actor {
                        return Err(DomainError::PermissionDenied.into());
                    }
                }
                let restore = freeze
                    .as_ref()
                    .and_then(|r| r.get::<Option<String>, _>("from_status"))
                    .filter(|s| s != "frozen")
                    .unwrap_or_else(|| "active".to_string());
                let affected =
                    sqlx::query("UPDATE users SET status = ? WHERE id = ? AND status = 'frozen'")
                        .bind(&restore)
                        .bind(user_id)
                        .execute(&mut *tx)
                        .await
                        .map_err(map_err)?
                        .rows_affected();
                if affected != 1 {
                    return Err(DomainError::InvalidUserState.into());
                }
                insert_event(
                    &mut tx,
                    tenant_id,
                    user_id,
                    "unfreeze",
                    Some("frozen"),
                    Some(&restore),
                    reason,
                    actor,
                    &now,
                )
                .await
                .map_err(map_err)?;
                tx.commit().await.map_err(map_err)?;
                Ok(())
            }
            Database::Postgres(pool) => {
                let mut tx = pool.begin().await.map_err(map_err)?;
                let member = sqlx::query_scalar::<_, i64>(
                    "SELECT COUNT(*) FROM tenant_members WHERE tenant_id = $1 AND user_id = $2 AND status = 'active'",
                )
                .bind(tenant_id)
                .bind(user_id)
                .fetch_one(&mut *tx)
                .await
                .map_err(map_err)?;
                if member != 1 {
                    return Err(DomainError::NotFound.into());
                }
                let status =
                    sqlx::query_scalar::<_, String>("SELECT status FROM users WHERE id = $1")
                        .bind(user_id)
                        .fetch_optional(&mut *tx)
                        .await
                        .map_err(map_err)?;
                let Some(status) = status else {
                    return Err(DomainError::NotFound.into());
                };
                if status != "frozen" {
                    return Err(DomainError::InvalidUserState.into());
                }
                let freeze = sqlx::query(
                    "SELECT actor_user_id, from_status FROM risk_events \
                     WHERE tenant_id = $1 AND user_id = $2 AND action = 'freeze' \
                     ORDER BY created_at DESC, id DESC LIMIT 1",
                )
                .bind(tenant_id)
                .bind(user_id)
                .fetch_optional(&mut *tx)
                .await
                .map_err(map_err)?;
                if let Some(row) = &freeze {
                    let freezer: String = row.get("actor_user_id");
                    if freezer == actor {
                        return Err(DomainError::PermissionDenied.into());
                    }
                }
                let restore = freeze
                    .as_ref()
                    .and_then(|r| r.get::<Option<String>, _>("from_status"))
                    .filter(|s| s != "frozen")
                    .unwrap_or_else(|| "active".to_string());
                let affected =
                    sqlx::query("UPDATE users SET status = $1 WHERE id = $2 AND status = 'frozen'")
                        .bind(&restore)
                        .bind(user_id)
                        .execute(&mut *tx)
                        .await
                        .map_err(map_err)?
                        .rows_affected();
                if affected != 1 {
                    return Err(DomainError::InvalidUserState.into());
                }
                insert_event_pg(
                    &mut tx,
                    tenant_id,
                    user_id,
                    "unfreeze",
                    Some("frozen"),
                    Some(&restore),
                    reason,
                    actor,
                    &now,
                )
                .await
                .map_err(map_err)?;
                tx.commit().await.map_err(map_err)?;
                Ok(())
            }
        }
    }

    /// Audit trail for the active tenant, newest first.
    pub async fn list_risk_events(
        &self,
        tenant_id: &str,
        limit: i64,
    ) -> Result<Vec<RiskEventRow>, DbError> {
        match self {
            Database::Sqlite(pool) => {
                let rows = sqlx::query(&format!(
                    "SELECT {EVENT_COLS} FROM risk_events WHERE tenant_id = ? \
                     ORDER BY created_at DESC, id DESC LIMIT ?"
                ))
                .bind(tenant_id)
                .bind(limit)
                .fetch_all(pool)
                .await
                .map_err(map_err)?;
                Ok(rows.iter().map(event_from_sqlite).collect())
            }
            Database::Postgres(pool) => {
                let rows = sqlx::query(&format!(
                    "SELECT {EVENT_COLS} FROM risk_events WHERE tenant_id = $1 \
                     ORDER BY created_at DESC, id DESC LIMIT $2"
                ))
                .bind(tenant_id)
                .bind(limit)
                .fetch_all(pool)
                .await
                .map_err(map_err)?;
                Ok(rows.iter().map(event_from_pg).collect())
            }
        }
    }
}

fn map_err(err: sqlx::Error) -> DbError {
    DbError::Sqlx(err)
}
