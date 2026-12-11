//! Billing persistence (Phase 14 plan 02, SAAS-03): the plan catalog,
//! usage metering per calendar month, quota checks and the plan-change
//! audit trail.
//!
//! **Provisional catalog (D10 open sub-item).** The owner did not confirm
//! tiers/prices in-session on 2026-12-10; the recommended catalog below is
//! implemented as data so a confirmed answer swaps one constant block.
//! Amounts are integer satang (D02 style — never a real-money capture;
//! collection stays D06-gated).

use chrono::Utc;
use sqlx::Row;
use uuid::Uuid;
use xpay_domain::DomainError;

use crate::{Database, DbError};

/// One billing plan in the catalog.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PlanDef {
    pub id: &'static str,
    pub name: &'static str,
    /// Price per calendar month in integer satang (0 = free).
    pub price_satang: i64,
    /// Monthly count quotas: (metric, limit). Volume metrics are metered
    /// but unbounded (no overage pricing until the owner sets it).
    pub quotas: &'static [(&'static str, i64)],
}

/// Provisional catalog — pending D10 confirmation.
pub const PLANS: &[PlanDef] = &[
    PlanDef {
        id: "free",
        name: "Free",
        price_satang: 0,
        quotas: &[("deposits_count", 100), ("withdrawals_count", 100)],
    },
    PlanDef {
        id: "pro",
        name: "Pro",
        price_satang: 99_900,
        quotas: &[("deposits_count", 10_000), ("withdrawals_count", 10_000)],
    },
    PlanDef {
        id: "business",
        name: "Business",
        price_satang: 299_900,
        quotas: &[
            ("deposits_count", 1_000_000),
            ("withdrawals_count", 1_000_000),
        ],
    },
];

/// Plan assigned to every tenant unless changed (matches the 0004 default).
pub const DEFAULT_PLAN: &str = "free";

/// One issued-or-pending invoice document (demo issuance, D06 partial).
#[derive(Debug, Clone)]
pub struct InvoiceRow {
    pub id: String,
    pub tenant_id: String,
    pub invoice_number: String,
    pub period_ym: String,
    pub plan: String,
    /// draft | issued | paid | void
    pub status: String,
    pub currency: String,
    pub total_satang: i64,
    pub lines_json: String,
    pub created_by: String,
    pub created_at: String,
    pub issued_at: Option<String>,
    pub paid_at: Option<String>,
    pub paid_manual_by: Option<String>,
    pub notes: Option<String>,
}

const INVOICE_COLS: &str = "id, tenant_id, invoice_number, period_ym, plan, status, currency, \
                            total_satang, lines_json, created_by, created_at, issued_at, \
                            paid_at, paid_manual_by, notes";

fn invoice_from_sqlite(r: &sqlx::sqlite::SqliteRow) -> InvoiceRow {
    InvoiceRow {
        id: r.get("id"),
        tenant_id: r.get("tenant_id"),
        invoice_number: r.get("invoice_number"),
        period_ym: r.get("period_ym"),
        plan: r.get("plan"),
        status: r.get("status"),
        currency: r.get("currency"),
        total_satang: r.get("total_satang"),
        lines_json: r.get("lines_json"),
        created_by: r.get("created_by"),
        created_at: r.get("created_at"),
        issued_at: r.get("issued_at"),
        paid_at: r.get("paid_at"),
        paid_manual_by: r.get("paid_manual_by"),
        notes: r.get("notes"),
    }
}

fn invoice_from_pg(r: &sqlx::postgres::PgRow) -> InvoiceRow {
    InvoiceRow {
        id: r.get("id"),
        tenant_id: r.get("tenant_id"),
        invoice_number: r.get("invoice_number"),
        period_ym: r.get("period_ym"),
        plan: r.get("plan"),
        status: r.get("status"),
        currency: r.get("currency"),
        total_satang: r.get("total_satang"),
        lines_json: r.get("lines_json"),
        created_by: r.get("created_by"),
        created_at: r.get("created_at"),
        issued_at: r.get("issued_at"),
        paid_at: r.get("paid_at"),
        paid_manual_by: r.get("paid_manual_by"),
        notes: r.get("notes"),
    }
}

/// `YYYY-MM` period shape (the only accepted invoice period form).
pub fn valid_period_ym(period: &str) -> bool {
    let bytes = period.as_bytes();
    bytes.len() == 7
        && bytes[4] == b'-'
        && bytes[..4].iter().all(u8::is_ascii_digit)
        && bytes[5..].iter().all(u8::is_ascii_digit)
        && std::str::from_utf8(&bytes[5..7])
            .ok()
            .and_then(|m| m.parse::<u8>().ok())
            .is_some_and(|m| (1..=12).contains(&m))
}

/// Look up a plan by id.
pub fn plan_def(id: &str) -> Option<&'static PlanDef> {
    PLANS.iter().find(|p| p.id == id)
}

/// Current billing period key (`YYYY-MM`, UTC).
pub fn current_period_ym() -> String {
    Utc::now().format("%Y-%m").to_string()
}

impl Database {
    /// Current value of one usage metric for (tenant, period); 0 when unset.
    pub async fn get_usage(
        &self,
        tenant_id: &str,
        period_ym: &str,
        metric: &str,
    ) -> Result<i64, DbError> {
        match self {
            Database::Sqlite(pool) => {
                let row = sqlx::query(
                    "SELECT value FROM billing_usage WHERE tenant_id = ? AND period_ym = ? AND metric = ?",
                )
                .bind(tenant_id)
                .bind(period_ym)
                .bind(metric)
                .fetch_optional(pool)
                .await
                .map_err(map_err)?;
                Ok(row.map(|r| r.get::<i64, _>("value")).unwrap_or(0))
            }
            Database::Postgres(pool) => {
                let row = sqlx::query(
                    "SELECT value FROM billing_usage WHERE tenant_id = $1 AND period_ym = $2 AND metric = $3",
                )
                .bind(tenant_id)
                .bind(period_ym)
                .bind(metric)
                .fetch_optional(pool)
                .await
                .map_err(map_err)?;
                Ok(row.map(|r| r.get::<i64, _>("value")).unwrap_or(0))
            }
        }
    }

    /// Atomically add `delta` to a usage counter and return the new value.
    ///
    /// The UPSERT takes the row lock on both engines, so a quota check that
    /// reads the returned value inside the caller's transaction cannot race
    /// another concurrent bump.
    pub async fn bump_usage(
        &self,
        tenant_id: &str,
        period_ym: &str,
        metric: &str,
        delta: i64,
        conn: &mut sqlx::Transaction<'_, sqlx::Sqlite>,
    ) -> Result<i64, DbError> {
        // SQLite arm — see bump_usage_pg for PostgreSQL.
        let row = sqlx::query(
            "INSERT INTO billing_usage (tenant_id, period_ym, metric, value) VALUES (?, ?, ?, ?) \
             ON CONFLICT (tenant_id, period_ym, metric) DO UPDATE SET value = value + excluded.value \
             RETURNING value",
        )
        .bind(tenant_id)
        .bind(period_ym)
        .bind(metric)
        .bind(delta)
        .fetch_one(&mut **conn)
        .await
        .map_err(map_err)?;
        Ok(row.get::<i64, _>("value"))
    }

    /// PostgreSQL arm of [`Database::bump_usage`].
    pub async fn bump_usage_pg(
        &self,
        tenant_id: &str,
        period_ym: &str,
        metric: &str,
        delta: i64,
        conn: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    ) -> Result<i64, DbError> {
        let row = sqlx::query(
            "INSERT INTO billing_usage (tenant_id, period_ym, metric, value) VALUES ($1, $2, $3, $4) \
             ON CONFLICT (tenant_id, period_ym, metric) DO UPDATE SET value = billing_usage.value + excluded.value \
             RETURNING value",
        )
        .bind(tenant_id)
        .bind(period_ym)
        .bind(metric)
        .bind(delta)
        .fetch_one(&mut **conn)
        .await
        .map_err(map_err)?;
        Ok(row.get::<i64, _>("value"))
    }

    /// Read a tenant's current plan id (falls back to the default plan when
    /// the tenant row is missing — never happens for API-reachable tenants).
    pub async fn get_tenant_plan(&self, tenant_id: &str) -> Result<String, DbError> {
        match self.get_tenant(tenant_id).await? {
            Some(t) => Ok(t.plan),
            None => Ok(DEFAULT_PLAN.to_string()),
        }
    }

    /// Change a tenant's plan and write the audit row in one transaction.
    pub async fn set_tenant_plan(
        &self,
        tenant_id: &str,
        plan: &str,
        changed_by: &str,
    ) -> Result<(), DbError> {
        if plan_def(plan).is_none() {
            return Err(DomainError::InvalidConfig {
                field: "plan",
                reason: format!("unknown plan {plan}"),
            }
            .into());
        }
        let now = Utc::now().to_rfc3339();
        let change_id = Uuid::new_v4().to_string();
        match self {
            Database::Sqlite(pool) => {
                let mut tx = pool.begin().await.map_err(map_err)?;
                let prev = sqlx::query("SELECT plan FROM tenants WHERE id = ?")
                    .bind(tenant_id)
                    .fetch_optional(&mut *tx)
                    .await
                    .map_err(map_err)?
                    .map(|r| r.get::<String, _>("plan"));
                let Some(prev) = prev else {
                    return Err(DomainError::NotFound.into());
                };
                if prev != plan {
                    sqlx::query("UPDATE tenants SET plan = ?, updated_at = ? WHERE id = ?")
                        .bind(plan)
                        .bind(&now)
                        .bind(tenant_id)
                        .execute(&mut *tx)
                        .await
                        .map_err(map_err)?;
                    sqlx::query(
                        "INSERT INTO billing_plan_changes (id, tenant_id, from_plan, to_plan, changed_by, created_at) \
                         VALUES (?, ?, ?, ?, ?, ?)",
                    )
                    .bind(&change_id)
                    .bind(tenant_id)
                    .bind(&prev)
                    .bind(plan)
                    .bind(changed_by)
                    .bind(&now)
                    .execute(&mut *tx)
                    .await
                    .map_err(map_err)?;
                }
                tx.commit().await.map_err(map_err)?;
            }
            Database::Postgres(pool) => {
                let mut tx = pool.begin().await.map_err(map_err)?;
                let prev = sqlx::query("SELECT plan FROM tenants WHERE id = $1")
                    .bind(tenant_id)
                    .fetch_optional(&mut *tx)
                    .await
                    .map_err(map_err)?
                    .map(|r| r.get::<String, _>("plan"));
                let Some(prev) = prev else {
                    return Err(DomainError::NotFound.into());
                };
                if prev != plan {
                    sqlx::query("UPDATE tenants SET plan = $1, updated_at = $2 WHERE id = $3")
                        .bind(plan)
                        .bind(&now)
                        .bind(tenant_id)
                        .execute(&mut *tx)
                        .await
                        .map_err(map_err)?;
                    sqlx::query(
                        "INSERT INTO billing_plan_changes (id, tenant_id, from_plan, to_plan, changed_by, created_at) \
                         VALUES ($1, $2, $3, $4, $5, $6)",
                    )
                    .bind(&change_id)
                    .bind(tenant_id)
                    .bind(&prev)
                    .bind(plan)
                    .bind(changed_by)
                    .bind(&now)
                    .execute(&mut *tx)
                    .await
                    .map_err(map_err)?;
                }
                tx.commit().await.map_err(map_err)?;
            }
        }
        Ok(())
    }

    /// Quota limit for a count metric under the tenant's current plan;
    /// `None` when the metric is unbounded (or the plan is unknown — the
    /// default plan always carries the count quotas).
    pub async fn quota_limit(&self, tenant_id: &str, metric: &str) -> Result<Option<i64>, DbError> {
        let plan = self.get_tenant_plan(tenant_id).await?;
        Ok(plan_def(&plan)
            .and_then(|p| p.quotas.iter().find(|(m, _)| *m == metric))
            .map(|(_, limit)| *limit))
    }

    /// Plan-change audit rows for a tenant, newest first.
    pub async fn list_plan_changes(
        &self,
        tenant_id: &str,
        limit: i64,
    ) -> Result<Vec<(String, Option<String>, String, String, String)>, DbError> {
        // (created_at, from_plan, to_plan, changed_by, id)
        match self {
            Database::Sqlite(pool) => {
                let rows = sqlx::query(
                    "SELECT created_at, from_plan, to_plan, changed_by, id FROM billing_plan_changes \
                     WHERE tenant_id = ? ORDER BY created_at DESC, id LIMIT ?",
                )
                .bind(tenant_id)
                .bind(limit)
                .fetch_all(pool)
                .await
                .map_err(map_err)?;
                Ok(rows
                    .iter()
                    .map(|r| {
                        (
                            r.get::<String, _>("created_at"),
                            r.get::<Option<String>, _>("from_plan"),
                            r.get::<String, _>("to_plan"),
                            r.get::<String, _>("changed_by"),
                            r.get::<String, _>("id"),
                        )
                    })
                    .collect())
            }
            Database::Postgres(pool) => {
                let rows = sqlx::query(
                    "SELECT created_at, from_plan, to_plan, changed_by, id FROM billing_plan_changes \
                     WHERE tenant_id = $1 ORDER BY created_at DESC, id LIMIT $2",
                )
                .bind(tenant_id)
                .bind(limit)
                .fetch_all(pool)
                .await
                .map_err(map_err)?;
                Ok(rows
                    .iter()
                    .map(|r| {
                        (
                            r.get::<String, _>("created_at"),
                            r.get::<Option<String>, _>("from_plan"),
                            r.get::<String, _>("to_plan"),
                            r.get::<String, _>("changed_by"),
                            r.get::<String, _>("id"),
                        )
                    })
                    .collect())
            }
        }
    }

    /// Create a draft invoice for (tenant, period) with a snapshotted line
    /// set. A second live invoice for the same period hits the partial
    /// unique index (unique violation → conflict at the API layer); the
    /// handler pre-checks for a friendlier message.
    pub async fn create_invoice(
        &self,
        tenant_id: &str,
        period_ym: &str,
        plan: &str,
        total_satang: i64,
        lines_json: &str,
        created_by: &str,
    ) -> Result<InvoiceRow, DbError> {
        if !valid_period_ym(period_ym) {
            return Err(DomainError::InvalidConfig {
                field: "period_ym",
                reason: "expected YYYY-MM".into(),
            }
            .into());
        }
        let id = uuid::Uuid::new_v4().to_string();
        let number = format!(
            "INV-{}-{}",
            period_ym.replace('-', ""),
            &uuid::Uuid::new_v4().simple().to_string()[..8]
        );
        let now = Utc::now().to_rfc3339();
        match self {
            Database::Sqlite(pool) => {
                sqlx::query(
                    "INSERT INTO invoices (id, tenant_id, invoice_number, period_ym, plan, status, currency, total_satang, lines_json, created_by, created_at) \
                     VALUES (?, ?, ?, ?, ?, 'draft', 'THB', ?, ?, ?, ?)",
                )
                .bind(&id)
                .bind(tenant_id)
                .bind(&number)
                .bind(period_ym)
                .bind(plan)
                .bind(total_satang)
                .bind(lines_json)
                .bind(created_by)
                .bind(&now)
                .execute(pool)
                .await
                .map_err(map_err)?;
            }
            Database::Postgres(pool) => {
                sqlx::query(
                    "INSERT INTO invoices (id, tenant_id, invoice_number, period_ym, plan, status, currency, total_satang, lines_json, created_by, created_at) \
                     VALUES ($1, $2, $3, $4, $5, 'draft', 'THB', $6, $7, $8, $9)",
                )
                .bind(&id)
                .bind(tenant_id)
                .bind(&number)
                .bind(period_ym)
                .bind(plan)
                .bind(total_satang)
                .bind(lines_json)
                .bind(created_by)
                .bind(&now)
                .execute(pool)
                .await
                .map_err(map_err)?;
            }
        }
        self.get_invoice(&id, tenant_id)
            .await?
            .ok_or_else(|| DbError::Domain(DomainError::NotFound))
    }

    /// One invoice scoped to the tenant (another tenant reads as None).
    pub async fn get_invoice(
        &self,
        id: &str,
        tenant_id: &str,
    ) -> Result<Option<InvoiceRow>, DbError> {
        match self {
            Database::Sqlite(pool) => {
                let row = sqlx::query(&format!(
                    "SELECT {INVOICE_COLS} FROM invoices WHERE id = ? AND tenant_id = ?"
                ))
                .bind(id)
                .bind(tenant_id)
                .fetch_optional(pool)
                .await
                .map_err(map_err)?;
                Ok(row.as_ref().map(invoice_from_sqlite))
            }
            Database::Postgres(pool) => {
                let row = sqlx::query(&format!(
                    "SELECT {INVOICE_COLS} FROM invoices WHERE id = $1 AND tenant_id = $2"
                ))
                .bind(id)
                .bind(tenant_id)
                .fetch_optional(pool)
                .await
                .map_err(map_err)?;
                Ok(row.as_ref().map(invoice_from_pg))
            }
        }
    }

    /// A live (non-void) invoice already covering this tenant+period?
    pub async fn live_invoice_for_period(
        &self,
        tenant_id: &str,
        period_ym: &str,
    ) -> Result<bool, DbError> {
        match self {
            Database::Sqlite(pool) => {
                let n: i64 = sqlx::query_scalar(
                    "SELECT COUNT(*) FROM invoices WHERE tenant_id = ? AND period_ym = ? AND status != 'void'",
                )
                .bind(tenant_id)
                .bind(period_ym)
                .fetch_one(pool)
                .await
                .map_err(map_err)?;
                Ok(n > 0)
            }
            Database::Postgres(pool) => {
                let n: i64 = sqlx::query_scalar(
                    "SELECT COUNT(*) FROM invoices WHERE tenant_id = $1 AND period_ym = $2 AND status != 'void'",
                )
                .bind(tenant_id)
                .bind(period_ym)
                .fetch_one(pool)
                .await
                .map_err(map_err)?;
                Ok(n > 0)
            }
        }
    }

    /// All invoices of a tenant, newest first.
    pub async fn list_invoices(&self, tenant_id: &str) -> Result<Vec<InvoiceRow>, DbError> {
        match self {
            Database::Sqlite(pool) => {
                let rows = sqlx::query(&format!(
                    "SELECT {INVOICE_COLS} FROM invoices WHERE tenant_id = ? \
                     ORDER BY created_at DESC, id"
                ))
                .bind(tenant_id)
                .fetch_all(pool)
                .await
                .map_err(map_err)?;
                Ok(rows.iter().map(invoice_from_sqlite).collect())
            }
            Database::Postgres(pool) => {
                let rows = sqlx::query(&format!(
                    "SELECT {INVOICE_COLS} FROM invoices WHERE tenant_id = $1 \
                     ORDER BY created_at DESC, id"
                ))
                .bind(tenant_id)
                .fetch_all(pool)
                .await
                .map_err(map_err)?;
                Ok(rows.iter().map(invoice_from_pg).collect())
            }
        }
    }

    /// draft → issued (tenant-scoped guard). False when not draft.
    pub async fn issue_invoice(&self, id: &str, tenant_id: &str) -> Result<bool, DbError> {
        let now = Utc::now().to_rfc3339();
        let affected = match self {
            Database::Sqlite(pool) => sqlx::query(
                "UPDATE invoices SET status = 'issued', issued_at = ? \
                     WHERE id = ? AND tenant_id = ? AND status = 'draft'",
            )
            .bind(&now)
            .bind(id)
            .bind(tenant_id)
            .execute(pool)
            .await
            .map_err(map_err)?
            .rows_affected(),
            Database::Postgres(pool) => sqlx::query(
                "UPDATE invoices SET status = 'issued', issued_at = $1 \
                     WHERE id = $2 AND tenant_id = $3 AND status = 'draft'",
            )
            .bind(&now)
            .bind(id)
            .bind(tenant_id)
            .execute(pool)
            .await
            .map_err(map_err)?
            .rows_affected(),
        };
        Ok(affected == 1)
    }

    /// issued → paid via MANUAL demo marking (actor recorded; never a
    /// payment-processor reference — D06 full stays open).
    pub async fn pay_invoice(
        &self,
        id: &str,
        tenant_id: &str,
        actor: &str,
    ) -> Result<bool, DbError> {
        let now = Utc::now().to_rfc3339();
        let affected = match self {
            Database::Sqlite(pool) => sqlx::query(
                "UPDATE invoices SET status = 'paid', paid_at = ?, paid_manual_by = ? \
                     WHERE id = ? AND tenant_id = ? AND status = 'issued'",
            )
            .bind(&now)
            .bind(actor)
            .bind(id)
            .bind(tenant_id)
            .execute(pool)
            .await
            .map_err(map_err)?
            .rows_affected(),
            Database::Postgres(pool) => sqlx::query(
                "UPDATE invoices SET status = 'paid', paid_at = $1, paid_manual_by = $2 \
                     WHERE id = $3 AND tenant_id = $4 AND status = 'issued'",
            )
            .bind(&now)
            .bind(actor)
            .bind(id)
            .bind(tenant_id)
            .execute(pool)
            .await
            .map_err(map_err)?
            .rows_affected(),
        };
        Ok(affected == 1)
    }

    /// draft|issued → void with a required reason (stored in notes).
    pub async fn void_invoice(
        &self,
        id: &str,
        tenant_id: &str,
        reason: &str,
    ) -> Result<bool, DbError> {
        let note = format!("voided: {reason}");
        let affected = match self {
            Database::Sqlite(pool) => sqlx::query(
                "UPDATE invoices SET status = 'void', notes = ? \
                     WHERE id = ? AND tenant_id = ? AND status IN ('draft', 'issued')",
            )
            .bind(&note)
            .bind(id)
            .bind(tenant_id)
            .execute(pool)
            .await
            .map_err(map_err)?
            .rows_affected(),
            Database::Postgres(pool) => sqlx::query(
                "UPDATE invoices SET status = 'void', notes = $1 \
                     WHERE id = $2 AND tenant_id = $3 AND status IN ('draft', 'issued')",
            )
            .bind(&note)
            .bind(id)
            .bind(tenant_id)
            .execute(pool)
            .await
            .map_err(map_err)?
            .rows_affected(),
        };
        Ok(affected == 1)
    }
}

fn map_err(err: sqlx::Error) -> DbError {
    DbError::Sqlx(err)
}
