//! Settlement posting, wallet reserve/release, reversal, rebuild, and
//! outbox claim/delivery — the sole financial write path (ADR-0001).
//!
//! Money-moving helpers run inside **one database transaction**: ledger
//! entries + wallet projections + settlement record + outbox row.

use chrono::Utc;
use sqlx::Row;
use uuid::Uuid;
use xpay_domain::{
    legs_balance, Bucket, Deposit, DomainError, LedgerEntry, SettlementCommand, SettlementOutcome,
    Withdrawal, SYSTEM_TREASURY,
};

use crate::{Database, DbError};

fn now_rfc3339() -> String {
    Utc::now().to_rfc3339()
}

fn map_sqlx(err: sqlx::Error) -> DbError {
    DbError::Sqlx(err)
}

/// Synthetic assets authorized for demo postings (D02 pending).
pub const ALLOWED_ASSETS: &[&str] = &["USDS", "THBS", "GOLDS"];

fn check_asset(asset: &str) -> Result<(), DbError> {
    if ALLOWED_ASSETS.contains(&asset) {
        Ok(())
    } else {
        Err(DomainError::UnsupportedAsset(asset.to_string()).into())
    }
}

fn is_unique(err: &sqlx::Error) -> bool {
    match err {
        sqlx::Error::Database(db) => db.is_unique_violation(),
        _ => false,
    }
}

/// One outbox row claimed for delivery.
#[derive(Debug, Clone)]
pub struct ClaimedEvent {
    pub id: String,
    pub event_type: String,
    pub payload: String,
    pub claim_token: String,
}

// ---------------------------------------------------------------------------
// Row parsers
// ---------------------------------------------------------------------------

trait LedgerRow {
    fn to_entry(&self) -> LedgerEntry;
}
impl LedgerRow for sqlx::sqlite::SqliteRow {
    fn to_entry(&self) -> LedgerEntry {
        LedgerEntry {
            id: self.get("id"),
            settlement_id: self.get("settlement_id"),
            ledger_id: self.get("ledger_id"),
            asset: self.get("asset"),
            account_id: self.get("account_id"),
            bucket: self.get("bucket"),
            delta: self.get("delta"),
            entry_type: self.get("entry_type"),
            reverses_entry_id: self.get("reverses_entry_id"),
            user_id: self.get("user_id"),
            tenant_id: self.get("tenant_id"),
            created_at: self.get("created_at"),
        }
    }
}
impl LedgerRow for sqlx::postgres::PgRow {
    fn to_entry(&self) -> LedgerEntry {
        use sqlx::Row;
        let delta: i64 = match self.try_get::<i64, _>("delta") {
            Ok(v) => v,
            Err(_) => i64::from(self.get::<i32, _>("delta")),
        };
        LedgerEntry {
            id: self.get("id"),
            settlement_id: self.get("settlement_id"),
            ledger_id: self.get("ledger_id"),
            asset: self.get("asset"),
            account_id: self.get("account_id"),
            bucket: self.get("bucket"),
            delta,
            entry_type: self.get("entry_type"),
            reverses_entry_id: self.get("reverses_entry_id"),
            user_id: self.get("user_id"),
            tenant_id: self.get("tenant_id"),
            created_at: self.get("created_at"),
        }
    }
}

trait DepositRow {
    fn to_deposit(&self) -> Deposit;
}
impl DepositRow for sqlx::sqlite::SqliteRow {
    fn to_deposit(&self) -> Deposit {
        Deposit {
            id: self.get("id"),
            user_id: self.get("user_id"),
            tenant_id: self.get("tenant_id"),
            status: self.get("status"),
            reference: self.get("reference"),
            amount: self.get("amount"),
            currency: self.get("currency"),
            provider_id: self.get("provider_id"),
            subtransaction_id: self.get("subtransaction_id"),
            settlement_id: self.get("settlement_id"),
            ledger_id: self.get("ledger_id"),
            created_at: self.get("created_at"),
            updated_at: self.get("updated_at"),
        }
    }
}
impl DepositRow for sqlx::postgres::PgRow {
    fn to_deposit(&self) -> Deposit {
        use sqlx::Row;
        Deposit {
            id: self.get("id"),
            user_id: self.get("user_id"),
            tenant_id: self.get("tenant_id"),
            status: self.get("status"),
            reference: self.get("reference"),
            amount: self.get("amount"),
            currency: self.get("currency"),
            provider_id: self.get("provider_id"),
            subtransaction_id: self.get("subtransaction_id"),
            settlement_id: self.get("settlement_id"),
            ledger_id: self.get("ledger_id"),
            created_at: self.get("created_at"),
            updated_at: self.get("updated_at"),
        }
    }
}

trait WithdrawalRow {
    fn to_withdrawal(&self) -> Withdrawal;
}
impl WithdrawalRow for sqlx::sqlite::SqliteRow {
    fn to_withdrawal(&self) -> Withdrawal {
        Withdrawal {
            id: self.get("id"),
            user_id: self.get("user_id"),
            tenant_id: self.get("tenant_id"),
            status: self.get("status"),
            amount: self.get("amount"),
            currency: self.get("currency"),
            provider_id: self.get("provider_id"),
            subtransaction_id: self.get("subtransaction_id"),
            settlement_id: self.get("settlement_id"),
            ledger_id: self.get("ledger_id"),
            created_at: self.get("created_at"),
            updated_at: self.get("updated_at"),
        }
    }
}
impl WithdrawalRow for sqlx::postgres::PgRow {
    fn to_withdrawal(&self) -> Withdrawal {
        use sqlx::Row;
        Withdrawal {
            id: self.get("id"),
            user_id: self.get("user_id"),
            tenant_id: self.get("tenant_id"),
            status: self.get("status"),
            amount: self.get("amount"),
            currency: self.get("currency"),
            provider_id: self.get("provider_id"),
            subtransaction_id: self.get("subtransaction_id"),
            settlement_id: self.get("settlement_id"),
            ledger_id: self.get("ledger_id"),
            created_at: self.get("created_at"),
            updated_at: self.get("updated_at"),
        }
    }
}

impl Database {
    /// Tenant of a wallet account, or `None` when no such wallet exists
    /// (settlement legs may reference synthetic demo accounts).
    async fn wallet_tenant(&self, wallet_id: &str) -> Result<Option<String>, DbError> {
        match self {
            Database::Sqlite(pool) => {
                let row = sqlx::query("SELECT tenant_id FROM wallets WHERE id = ?")
                    .bind(wallet_id)
                    .fetch_optional(pool)
                    .await
                    .map_err(map_sqlx)?;
                Ok(row.map(|r| r.get::<String, _>("tenant_id")))
            }
            Database::Postgres(pool) => {
                let row = sqlx::query("SELECT tenant_id FROM wallets WHERE id = $1")
                    .bind(wallet_id)
                    .fetch_optional(pool)
                    .await
                    .map_err(map_sqlx)?;
                Ok(row.map(|r| r.get::<String, _>("tenant_id")))
            }
        }
    }

    /// Atomically post a settlement in the caller's tenant (ADR-0001 §22;
    /// D10 tenancy: legs may only move wallets of `tenant_id`, and a
    /// replaying idempotency key owned by another tenant is a conflict).
    pub async fn post_settlement(
        &self,
        tenant_id: &str,
        cmd: &SettlementCommand,
    ) -> Result<SettlementOutcome, DbError> {
        legs_balance(&cmd.legs).map_err(DbError::Domain)?;
        for leg in &cmd.legs {
            check_asset(&leg.asset)?;
        }
        if cmd.idempotency_key.trim().is_empty() {
            return Err(DomainError::InvalidConfig {
                field: "idempotency_key",
                reason: "must not be empty".into(),
            }
            .into());
        }

        // Cross-tenant write guard: a known wallet must belong to the
        // caller's tenant. Unknown (synthetic demo) accounts keep the
        // pre-tenancy demo semantics. NotFound hides existence.
        for leg in &cmd.legs {
            if leg.account_id == SYSTEM_TREASURY {
                continue;
            }
            if let Some(wallet_tenant) = self.wallet_tenant(&leg.account_id).await? {
                if wallet_tenant != tenant_id {
                    return Err(DomainError::NotFound.into());
                }
            }
        }

        // Replay fast path.
        if let Some((status, request_json, result_json, stored_tenant)) =
            self.get_settlement_by_key(&cmd.idempotency_key).await?
        {
            if stored_tenant != tenant_id {
                // Key exists but belongs to another tenant: never leak its
                // stored result across tenants.
                return Err(DomainError::IdempotencyConflict.into());
            }
            let stored: serde_json::Value =
                serde_json::from_str(&request_json).unwrap_or(serde_json::Value::Null);
            let incoming = serde_json::to_value(cmd).unwrap_or(serde_json::Value::Null);
            if stored != incoming {
                return Err(DomainError::IdempotencyConflict.into());
            }
            let mut outcome: SettlementOutcome =
                serde_json::from_str(&result_json).map_err(|e| DomainError::InvalidConfig {
                    field: "result_json",
                    reason: e.to_string(),
                })?;
            outcome.first_post = false;
            let _ = status;
            return Ok(outcome);
        }

        // Pre-check funds for wallet debits.
        for leg in &cmd.legs {
            if leg.delta < 0 && leg.bucket == Bucket::Available && leg.account_id != SYSTEM_TREASURY
            {
                let have = self
                    .wallet_balance_amount(&leg.account_id, &leg.asset, Bucket::Available)
                    .await?;
                if have < -leg.delta {
                    return Err(DomainError::InsufficientFunds {
                        need: -leg.delta,
                        have,
                    }
                    .into());
                }
            }
        }

        let settlement_id = Uuid::new_v4().to_string();
        let ledger_id = Uuid::new_v4().to_string();
        let now = now_rfc3339();
        let request_json = serde_json::to_string(cmd).map_err(|e| DomainError::InvalidConfig {
            field: "command",
            reason: e.to_string(),
        })?;
        let entry_ids: Vec<String> = (0..cmd.legs.len())
            .map(|_| Uuid::new_v4().to_string())
            .collect();
        let entries: Vec<(String, &xpay_domain::SettlementLeg)> =
            entry_ids.iter().cloned().zip(cmd.legs.iter()).collect();

        let outcome_partial = SettlementOutcome {
            settlement_id: settlement_id.clone(),
            ledger_id: ledger_id.clone(),
            status: "posted".into(),
            first_post: true,
            entry_ids: entry_ids.clone(),
        };
        let result_json =
            serde_json::to_string(&outcome_partial).map_err(|e| DomainError::InvalidConfig {
                field: "outcome",
                reason: e.to_string(),
            })?;
        let outbox_payload = serde_json::json!({
            "settlement_id": settlement_id,
            "ledger_id": ledger_id,
            "tenant_id": tenant_id,
            "idempotency_key": cmd.idempotency_key,
            "correlation_id": cmd.correlation_id,
            "meta": cmd.meta,
            "event_type": cmd.event_type,
        })
        .to_string();
        let outbox_type = format!("settlement.{}", cmd.command_type);

        match self {
            Database::Sqlite(pool) => {
                let mut tx = pool.begin().await.map_err(map_sqlx)?;
                sqlx::query(
                    "INSERT INTO settlements (id, idempotency_key, tenant_id, command_type, status, request_json, result_json, created_at) \
                     VALUES (?, ?, ?, ?, 'posted', ?, ?, ?)",
                )
                .bind(&settlement_id)
                .bind(&cmd.idempotency_key)
                .bind(tenant_id)
                .bind(&cmd.command_type)
                .bind(&request_json)
                .bind(&result_json)
                .bind(&now)
                .execute(&mut *tx)
                .await
                .map_err(|e| {
                    if is_unique(&e) {
                        DbError::Domain(DomainError::IdempotencyConflict)
                    } else {
                        map_sqlx(e)
                    }
                })?;

                for (eid, leg) in &entries {
                    sqlx::query(
                        "INSERT INTO ledger_entries \
                         (id, settlement_id, ledger_id, asset, account_id, bucket, delta, entry_type, reverses_entry_id, user_id, tenant_id, created_at) \
                         VALUES (?, ?, ?, ?, ?, ?, ?, 'post', NULL, ?, ?, ?)",
                    )
                    .bind(eid)
                    .bind(&settlement_id)
                    .bind(&ledger_id)
                    .bind(&leg.asset)
                    .bind(&leg.account_id)
                    .bind(leg.bucket.as_str())
                    .bind(leg.delta)
                    .bind(&leg.user_id)
                    .bind(tenant_id)
                    .bind(&now)
                    .execute(&mut *tx)
                    .await
                    .map_err(map_sqlx)?;

                    apply_delta_sqlite(&mut tx, &leg.account_id, &leg.asset, leg.bucket, leg.delta)
                        .await?;
                }

                sqlx::query(
                    "INSERT INTO outbox_events (id, event_type, payload, created_at, published_at) \
                     VALUES (?, ?, ?, ?, NULL)",
                )
                .bind(Uuid::new_v4().to_string())
                .bind(&outbox_type)
                .bind(&outbox_payload)
                .bind(&now)
                .execute(&mut *tx)
                .await
                .map_err(map_sqlx)?;

                tx.commit().await.map_err(map_sqlx)?;
            }
            Database::Postgres(pool) => {
                let mut tx = pool.begin().await.map_err(map_sqlx)?;
                sqlx::query(
                    "INSERT INTO settlements (id, idempotency_key, tenant_id, command_type, status, request_json, result_json, created_at) \
                     VALUES ($1, $2, $3, $4, 'posted', $5, $6, $7)",
                )
                .bind(&settlement_id)
                .bind(&cmd.idempotency_key)
                .bind(tenant_id)
                .bind(&cmd.command_type)
                .bind(&request_json)
                .bind(&result_json)
                .bind(&now)
                .execute(&mut *tx)
                .await
                .map_err(|e| {
                    if is_unique(&e) {
                        DbError::Domain(DomainError::IdempotencyConflict)
                    } else {
                        map_sqlx(e)
                    }
                })?;

                for (eid, leg) in &entries {
                    sqlx::query(
                        "INSERT INTO ledger_entries \
                         (id, settlement_id, ledger_id, asset, account_id, bucket, delta, entry_type, reverses_entry_id, user_id, tenant_id, created_at) \
                         VALUES ($1, $2, $3, $4, $5, $6, $7, 'post', NULL, $8, $9, $10)",
                    )
                    .bind(eid)
                    .bind(&settlement_id)
                    .bind(&ledger_id)
                    .bind(&leg.asset)
                    .bind(&leg.account_id)
                    .bind(leg.bucket.as_str())
                    .bind(leg.delta)
                    .bind(&leg.user_id)
                    .bind(tenant_id)
                    .bind(&now)
                    .execute(&mut *tx)
                    .await
                    .map_err(map_sqlx)?;

                    apply_delta_pg(&mut tx, &leg.account_id, &leg.asset, leg.bucket, leg.delta)
                        .await?;
                }

                sqlx::query(
                    "INSERT INTO outbox_events (id, event_type, payload, created_at, published_at) \
                     VALUES ($1, $2, $3, $4, NULL)",
                )
                .bind(Uuid::new_v4().to_string())
                .bind(&outbox_type)
                .bind(&outbox_payload)
                .bind(&now)
                .execute(&mut *tx)
                .await
                .map_err(map_sqlx)?;

                tx.commit().await.map_err(map_sqlx)?;
            }
        }

        Ok(outcome_partial)
    }

    /// Reserve: available → reserved (projection only).
    pub async fn reserve_funds(
        &self,
        wallet_id: &str,
        asset: &str,
        amount: i64,
    ) -> Result<(), DbError> {
        check_asset(asset)?;
        if amount <= 0 {
            return Err(DomainError::InvalidConfig {
                field: "amount",
                reason: "must be positive".into(),
            }
            .into());
        }
        let affected = match self {
            Database::Sqlite(pool) => sqlx::query(
                "UPDATE wallet_balances SET available = available - ?, reserved = reserved + ? \
                     WHERE wallet_id = ? AND asset = ? AND available >= ?",
            )
            .bind(amount)
            .bind(amount)
            .bind(wallet_id)
            .bind(asset)
            .bind(amount)
            .execute(pool)
            .await
            .map_err(map_sqlx)?
            .rows_affected(),
            Database::Postgres(pool) => sqlx::query(
                "UPDATE wallet_balances SET available = available - $1, reserved = reserved + $1 \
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
        if affected != 1 {
            let have = self
                .wallet_balance_amount(wallet_id, asset, Bucket::Available)
                .await?;
            return Err(DomainError::InsufficientFunds { need: amount, have }.into());
        }
        Ok(())
    }

    /// Release: reserved → available.
    pub async fn release_funds(
        &self,
        wallet_id: &str,
        asset: &str,
        amount: i64,
    ) -> Result<(), DbError> {
        check_asset(asset)?;
        if amount <= 0 {
            return Err(DomainError::InvalidConfig {
                field: "amount",
                reason: "must be positive".into(),
            }
            .into());
        }
        let affected = match self {
            Database::Sqlite(pool) => sqlx::query(
                "UPDATE wallet_balances SET reserved = reserved - ?, available = available + ? \
                     WHERE wallet_id = ? AND asset = ? AND reserved >= ?",
            )
            .bind(amount)
            .bind(amount)
            .bind(wallet_id)
            .bind(asset)
            .bind(amount)
            .execute(pool)
            .await
            .map_err(map_sqlx)?
            .rows_affected(),
            Database::Postgres(pool) => sqlx::query(
                "UPDATE wallet_balances SET reserved = reserved - $1, available = available + $1 \
                     WHERE wallet_id = $2 AND asset = $3 AND reserved >= $1",
            )
            .bind(amount)
            .bind(wallet_id)
            .bind(asset)
            .execute(pool)
            .await
            .map_err(map_sqlx)?
            .rows_affected(),
        };
        if affected != 1 {
            let have = self
                .wallet_balance_amount(wallet_id, asset, Bucket::Reserved)
                .await?;
            return Err(DomainError::InsufficientFunds { need: amount, have }.into());
        }
        Ok(())
    }

    /// Reverse a settlement by appending compensating entries (one tx).
    pub async fn reverse_settlement(
        &self,
        tenant_id: &str,
        original_settlement_id: &str,
        idempotency_key: &str,
    ) -> Result<SettlementOutcome, DbError> {
        let originals = self
            .ledger_entries_for_settlement(original_settlement_id)
            .await?;
        if originals.is_empty() || originals.iter().any(|e| e.tenant_id != tenant_id) {
            // Missing, or posted in another tenant — existence hidden.
            return Err(DomainError::NotFound.into());
        }
        let mut legs = Vec::new();
        for e in &originals {
            legs.push(xpay_domain::SettlementLeg {
                account_id: e.account_id.clone(),
                user_id: e.user_id.clone(),
                asset: e.asset.clone(),
                bucket: Bucket::parse(&e.bucket).ok_or_else(|| DomainError::InvalidConfig {
                    field: "bucket",
                    reason: e.bucket.clone(),
                })?,
                delta: -e.delta,
            });
        }
        let cmd = SettlementCommand {
            idempotency_key: idempotency_key.to_string(),
            command_type: "reversal".into(),
            legs,
            correlation_id: None,
            event_type: "settlement.reversed".into(),
            meta: serde_json::json!({ "reverses_settlement_id": original_settlement_id }),
        };
        let outcome = self.post_settlement(tenant_id, &cmd).await?;
        // Tag new entries as reversals linking back to originals.
        for (new_id, old) in outcome.entry_ids.iter().zip(originals.iter()) {
            match self {
                Database::Sqlite(pool) => {
                    sqlx::query(
                        "UPDATE ledger_entries SET entry_type = 'reversal', reverses_entry_id = ? WHERE id = ?",
                    )
                    .bind(&old.id)
                    .bind(new_id)
                    .execute(pool)
                    .await
                    .map_err(map_sqlx)?;
                }
                Database::Postgres(pool) => {
                    sqlx::query(
                        "UPDATE ledger_entries SET entry_type = 'reversal', reverses_entry_id = $1 WHERE id = $2",
                    )
                    .bind(&old.id)
                    .bind(new_id)
                    .execute(pool)
                    .await
                    .map_err(map_sqlx)?;
                }
            }
        }
        Ok(outcome)
    }

    /// Rebuild wallet_balances from ledger; returns recomputed rows.
    pub async fn rebuild_wallet_balances(
        &self,
        wallet_id: &str,
    ) -> Result<Vec<(String, i64, i64, i64, i64)>, DbError> {
        let groups: Vec<(String, String, i64)> = match self {
            Database::Sqlite(pool) => {
                let rows = sqlx::query(
                    "SELECT asset, bucket, SUM(delta) AS total FROM ledger_entries \
                     WHERE account_id = ? GROUP BY asset, bucket",
                )
                .bind(wallet_id)
                .fetch_all(pool)
                .await
                .map_err(map_sqlx)?;
                rows.iter()
                    .map(|r| {
                        (
                            r.get::<String, _>("asset"),
                            r.get::<String, _>("bucket"),
                            r.get::<i64, _>("total"),
                        )
                    })
                    .collect()
            }
            Database::Postgres(pool) => {
                let rows = sqlx::query(
                    "SELECT asset, bucket, SUM(delta)::BIGINT AS total FROM ledger_entries \
                     WHERE account_id = $1 GROUP BY asset, bucket",
                )
                .bind(wallet_id)
                .fetch_all(pool)
                .await
                .map_err(map_sqlx)?;
                rows.iter()
                    .map(|r| {
                        (
                            r.get::<String, _>("asset"),
                            r.get::<String, _>("bucket"),
                            r.get::<i64, _>("total"),
                        )
                    })
                    .collect()
            }
        };

        use std::collections::BTreeMap;
        let mut map: BTreeMap<String, [i64; 4]> = BTreeMap::new();
        for (asset, bucket, total) in groups {
            let slot = map.entry(asset).or_insert([0; 4]);
            match bucket.as_str() {
                "available" => slot[0] += total,
                "reserved" => slot[1] += total,
                "locked" => slot[2] += total,
                "pending" => slot[3] += total,
                _ => {}
            }
        }
        for (asset, s) in &map {
            self.upsert_balance(wallet_id, asset, s[0], s[1], s[2], s[3])
                .await?;
        }
        Ok(map
            .into_iter()
            .map(|(a, s)| (a, s[0], s[1], s[2], s[3]))
            .collect())
    }

    /// Sum of ledger deltas for (account, asset).
    pub async fn account_net(&self, account_id: &str, asset: &str) -> Result<i64, DbError> {
        match self {
            Database::Sqlite(pool) => {
                sqlx::query_scalar::<_, i64>(
                    "SELECT COALESCE(SUM(delta), 0) FROM ledger_entries WHERE account_id = ? AND asset = ?",
                )
                .bind(account_id)
                .bind(asset)
                .fetch_one(pool)
                .await
                .map_err(map_sqlx)
            }
            Database::Postgres(pool) => {
                sqlx::query_scalar::<_, i64>(
                    "SELECT COALESCE(SUM(delta), 0)::BIGINT FROM ledger_entries WHERE account_id = $1 AND asset = $2",
                )
                .bind(account_id)
                .bind(asset)
                .fetch_one(pool)
                .await
                .map_err(map_sqlx)
            }
        }
    }

    /// Entries for one settlement.
    pub async fn ledger_entries_for_settlement(
        &self,
        settlement_id: &str,
    ) -> Result<Vec<LedgerEntry>, DbError> {
        const COLS: &str = "id, settlement_id, ledger_id, asset, account_id, bucket, delta, entry_type, reverses_entry_id, user_id, tenant_id, created_at";
        match self {
            Database::Sqlite(pool) => {
                let rows = sqlx::query(&format!(
                    "SELECT {COLS} FROM ledger_entries WHERE settlement_id = ? ORDER BY created_at, id"
                ))
                .bind(settlement_id)
                .fetch_all(pool)
                .await
                .map_err(map_sqlx)?;
                Ok(rows.iter().map(|r| r.to_entry()).collect())
            }
            Database::Postgres(pool) => {
                let rows = sqlx::query(&format!(
                    "SELECT {COLS} FROM ledger_entries WHERE settlement_id = $1 ORDER BY created_at, id"
                ))
                .bind(settlement_id)
                .fetch_all(pool)
                .await
                .map_err(map_sqlx)?;
                Ok(rows.iter().map(|r| r.to_entry()).collect())
            }
        }
    }

    /// Statement for one user inside one tenant (ownership + D10 tenancy).
    pub async fn ledger_entries_for_user(
        &self,
        tenant_id: &str,
        user_id: &str,
        limit: i64,
    ) -> Result<Vec<LedgerEntry>, DbError> {
        const COLS: &str = "id, settlement_id, ledger_id, asset, account_id, bucket, delta, entry_type, reverses_entry_id, user_id, tenant_id, created_at";
        match self {
            Database::Sqlite(pool) => {
                let rows = sqlx::query(&format!(
                    "SELECT {COLS} FROM ledger_entries WHERE tenant_id = ? AND user_id = ? ORDER BY created_at, id LIMIT ?"
                ))
                .bind(tenant_id)
                .bind(user_id)
                .bind(limit)
                .fetch_all(pool)
                .await
                .map_err(map_sqlx)?;
                Ok(rows.iter().map(|r| r.to_entry()).collect())
            }
            Database::Postgres(pool) => {
                let rows = sqlx::query(&format!(
                    "SELECT {COLS} FROM ledger_entries WHERE tenant_id = $1 AND user_id = $2 ORDER BY created_at, id LIMIT $3"
                ))
                .bind(tenant_id)
                .bind(user_id)
                .bind(limit)
                .fetch_all(pool)
                .await
                .map_err(map_sqlx)?;
                Ok(rows.iter().map(|r| r.to_entry()).collect())
            }
        }
    }

    /// (status, request_json, result_json, tenant_id) by idempotency key.
    pub async fn get_settlement_by_key(
        &self,
        key: &str,
    ) -> Result<Option<(String, String, String, String)>, DbError> {
        let loaded = match self {
            Database::Sqlite(pool) => {
                sqlx::query(
                    "SELECT status, request_json, result_json, tenant_id FROM settlements WHERE idempotency_key = ?",
                )
                .bind(key)
                .fetch_optional(pool)
                .await
                .map_err(map_sqlx)?
                .map(|r| {
                    (
                        r.get::<String, _>("status"),
                        r.get::<String, _>("request_json"),
                        r.get::<String, _>("result_json"),
                        r.get::<String, _>("tenant_id"),
                    )
                })
            }
            Database::Postgres(pool) => {
                sqlx::query(
                    "SELECT status, request_json, result_json, tenant_id FROM settlements WHERE idempotency_key = $1",
                )
                .bind(key)
                .fetch_optional(pool)
                .await
                .map_err(map_sqlx)?
                .map(|r| {
                    (
                        r.get::<String, _>("status"),
                        r.get::<String, _>("request_json"),
                        r.get::<String, _>("result_json"),
                        r.get::<String, _>("tenant_id"),
                    )
                })
            }
        };
        Ok(loaded)
    }

    /// Claim unpublished outbox rows atomically (safe with two pollers).
    pub async fn claim_outbox(&self, limit: i64) -> Result<Vec<ClaimedEvent>, DbError> {
        let token = Uuid::new_v4().to_string();
        let now = now_rfc3339();
        let mut claimed = Vec::new();

        match self {
            Database::Sqlite(pool) => {
                // Single atomic UPDATE…RETURNING so two pollers cannot both
                // claim the same row (SQLite has no FOR UPDATE SKIP LOCKED).
                let rows = sqlx::query(
                    "UPDATE outbox_events \
                     SET claimed_at = ?, claim_token = ? \
                     WHERE id IN ( \
                       SELECT id FROM outbox_events \
                       WHERE published_at IS NULL AND claimed_at IS NULL \
                       ORDER BY created_at, id LIMIT ? \
                     ) AND claimed_at IS NULL \
                     RETURNING id, event_type, payload",
                )
                .bind(&now)
                .bind(&token)
                .bind(limit)
                .fetch_all(pool)
                .await
                .map_err(map_sqlx)?;
                for r in &rows {
                    claimed.push(ClaimedEvent {
                        id: r.get("id"),
                        event_type: r.get("event_type"),
                        payload: r.get("payload"),
                        claim_token: token.clone(),
                    });
                }
            }
            Database::Postgres(pool) => {
                let mut tx = pool.begin().await.map_err(map_sqlx)?;
                let rows = sqlx::query(
                    "SELECT id, event_type, payload FROM outbox_events \
                     WHERE published_at IS NULL AND claimed_at IS NULL \
                     ORDER BY created_at, id LIMIT $1 \
                     FOR UPDATE SKIP LOCKED",
                )
                .bind(limit)
                .fetch_all(&mut *tx)
                .await
                .map_err(map_sqlx)?;
                for r in &rows {
                    let id: String = r.get("id");
                    let et: String = r.get("event_type");
                    let pl: String = r.get("payload");
                    sqlx::query(
                        "UPDATE outbox_events SET claimed_at = $1, claim_token = $2 WHERE id = $3 AND claimed_at IS NULL",
                    )
                    .bind(&now)
                    .bind(&token)
                    .bind(&id)
                    .execute(&mut *tx)
                    .await
                    .map_err(map_sqlx)?;
                    claimed.push(ClaimedEvent {
                        id,
                        event_type: et,
                        payload: pl,
                        claim_token: token.clone(),
                    });
                }
                tx.commit().await.map_err(map_sqlx)?;
            }
        }
        Ok(claimed)
    }

    /// Mark event delivered.
    pub async fn mark_outbox_published(&self, event_id: &str) -> Result<(), DbError> {
        let now = now_rfc3339();
        match self {
            Database::Sqlite(pool) => {
                sqlx::query(
                    "UPDATE outbox_events SET published_at = ?, claimed_at = NULL, claim_token = NULL \
                     WHERE id = ? AND published_at IS NULL",
                )
                .bind(&now)
                .bind(event_id)
                .execute(pool)
                .await
                .map_err(map_sqlx)?;
            }
            Database::Postgres(pool) => {
                sqlx::query(
                    "UPDATE outbox_events SET published_at = $1, claimed_at = NULL, claim_token = NULL \
                     WHERE id = $2 AND published_at IS NULL",
                )
                .bind(&now)
                .bind(event_id)
                .execute(pool)
                .await
                .map_err(map_sqlx)?;
            }
        }
        Ok(())
    }

    /// Release claims older than the cutoff (crash recovery).
    pub async fn release_stale_outbox_claims(&self, older_than: &str) -> Result<u64, DbError> {
        let n = match self {
            Database::Sqlite(pool) => sqlx::query(
                "UPDATE outbox_events SET claimed_at = NULL, claim_token = NULL \
                     WHERE published_at IS NULL AND claimed_at IS NOT NULL AND claimed_at < ?",
            )
            .bind(older_than)
            .execute(pool)
            .await
            .map_err(map_sqlx)?
            .rows_affected(),
            Database::Postgres(pool) => sqlx::query(
                "UPDATE outbox_events SET claimed_at = NULL, claim_token = NULL \
                     WHERE published_at IS NULL AND claimed_at IS NOT NULL AND claimed_at < $1",
            )
            .bind(older_than)
            .execute(pool)
            .await
            .map_err(map_sqlx)?
            .rows_affected(),
        };
        Ok(n)
    }

    /// Consumer dedup before ack. True = first delivery (apply effect).
    pub async fn consumer_try_dedup(
        &self,
        consumer: &str,
        event_id: &str,
    ) -> Result<bool, DbError> {
        let now = now_rfc3339();
        let n = match self {
            Database::Sqlite(pool) => {
                sqlx::query(
                    "INSERT OR IGNORE INTO consumer_events (consumer, event_id, processed_at) VALUES (?, ?, ?)",
                )
                .bind(consumer)
                .bind(event_id)
                .bind(&now)
                .execute(pool)
                .await
                .map_err(map_sqlx)?
                .rows_affected()
            }
            Database::Postgres(pool) => {
                sqlx::query(
                    "INSERT INTO consumer_events (consumer, event_id, processed_at) VALUES ($1, $2, $3) \
                     ON CONFLICT (consumer, event_id) DO NOTHING",
                )
                .bind(consumer)
                .bind(event_id)
                .bind(&now)
                .execute(pool)
                .await
                .map_err(map_sqlx)?
                .rows_affected()
            }
        };
        Ok(n == 1)
    }

    // --- deposits ---

    pub async fn create_deposit(
        &self,
        tenant_id: &str,
        user_id: &str,
        reference: &str,
        amount: i64,
        currency: &str,
    ) -> Result<Deposit, DbError> {
        check_asset(currency)?;
        if amount <= 0 {
            return Err(DomainError::InvalidConfig {
                field: "amount",
                reason: "must be positive".into(),
            }
            .into());
        }
        let id = Uuid::new_v4().to_string();
        let now = now_rfc3339();
        let period = crate::billing::current_period_ym();
        let limit = self.quota_limit(tenant_id, "deposits_count").await?;
        // One transaction: quota bump (row lock = race-safe check), insert,
        // volume meter. Over-quota rolls back and writes nothing (402).
        match self {
            Database::Sqlite(pool) => {
                let mut tx = pool.begin().await.map_err(map_sqlx)?;
                let used = self
                    .bump_usage(tenant_id, &period, "deposits_count", 1, &mut tx)
                    .await?;
                if let Some(limit) = limit {
                    if used > limit {
                        tx.rollback().await.map_err(map_sqlx)?;
                        return Err(DomainError::QuotaExceeded {
                            metric: "deposits_count".into(),
                            limit,
                        }
                        .into());
                    }
                }
                sqlx::query(
                    "INSERT INTO deposits (id, user_id, tenant_id, status, reference, amount, currency, created_at, updated_at) \
                     VALUES (?, ?, ?, 'CREATED', ?, ?, ?, ?, ?)",
                )
                .bind(&id)
                .bind(user_id)
                .bind(tenant_id)
                .bind(reference)
                .bind(amount)
                .bind(currency)
                .bind(&now)
                .bind(&now)
                .execute(&mut *tx)
                .await
                .map_err(map_sqlx)?;
                self.bump_usage(tenant_id, &period, "deposits_volume", amount, &mut tx)
                    .await?;
                tx.commit().await.map_err(map_sqlx)?;
            }
            Database::Postgres(pool) => {
                let mut tx = pool.begin().await.map_err(map_sqlx)?;
                let used = self
                    .bump_usage_pg(tenant_id, &period, "deposits_count", 1, &mut tx)
                    .await?;
                if let Some(limit) = limit {
                    if used > limit {
                        tx.rollback().await.map_err(map_sqlx)?;
                        return Err(DomainError::QuotaExceeded {
                            metric: "deposits_count".into(),
                            limit,
                        }
                        .into());
                    }
                }
                sqlx::query(
                    "INSERT INTO deposits (id, user_id, tenant_id, status, reference, amount, currency, created_at, updated_at) \
                     VALUES ($1, $2, $3, 'CREATED', $4, $5, $6, $7, $8)",
                )
                .bind(&id)
                .bind(user_id)
                .bind(tenant_id)
                .bind(reference)
                .bind(amount)
                .bind(currency)
                .bind(&now)
                .bind(&now)
                .execute(&mut *tx)
                .await
                .map_err(map_sqlx)?;
                self.bump_usage_pg(tenant_id, &period, "deposits_volume", amount, &mut tx)
                    .await?;
                tx.commit().await.map_err(map_sqlx)?;
            }
        }
        self.get_deposit(&id, tenant_id)
            .await?
            .ok_or_else(|| DbError::Domain(DomainError::NotFound))
    }

    /// Read one deposit inside a tenant; another tenant's deposit reads as
    /// `None` (existence hidden).
    pub async fn get_deposit(&self, id: &str, tenant_id: &str) -> Result<Option<Deposit>, DbError> {
        const COLS: &str = "id, user_id, tenant_id, status, reference, amount, currency, provider_id, subtransaction_id, settlement_id, ledger_id, created_at, updated_at";
        match self {
            Database::Sqlite(pool) => {
                let row = sqlx::query(&format!(
                    "SELECT {COLS} FROM deposits WHERE id = ? AND tenant_id = ?"
                ))
                .bind(id)
                .bind(tenant_id)
                .fetch_optional(pool)
                .await
                .map_err(map_sqlx)?;
                Ok(row.map(|r| r.to_deposit()))
            }
            Database::Postgres(pool) => {
                let row = sqlx::query(&format!(
                    "SELECT {COLS} FROM deposits WHERE id = $1 AND tenant_id = $2"
                ))
                .bind(id)
                .bind(tenant_id)
                .fetch_optional(pool)
                .await
                .map_err(map_sqlx)?;
                Ok(row.map(|r| r.to_deposit()))
            }
        }
    }

    pub async fn cancel_deposit(&self, id: &str, tenant_id: &str) -> Result<Deposit, DbError> {
        let now = now_rfc3339();
        match self {
            Database::Sqlite(pool) => {
                sqlx::query(
                    "UPDATE deposits SET status = 'CANCELLED', updated_at = ? \
                     WHERE id = ? AND tenant_id = ? AND status IN ('CREATED', 'PENDING_PAYMENT')",
                )
                .bind(&now)
                .bind(id)
                .bind(tenant_id)
                .execute(pool)
                .await
                .map_err(map_sqlx)?;
            }
            Database::Postgres(pool) => {
                sqlx::query(
                    "UPDATE deposits SET status = 'CANCELLED', updated_at = $1 \
                     WHERE id = $2 AND tenant_id = $3 AND status IN ('CREATED', 'PENDING_PAYMENT')",
                )
                .bind(&now)
                .bind(id)
                .bind(tenant_id)
                .execute(pool)
                .await
                .map_err(map_sqlx)?;
            }
        }
        self.get_deposit(id, tenant_id)
            .await?
            .ok_or_else(|| DbError::Domain(DomainError::NotFound))
    }

    pub async fn upload_deposit_slip(&self, id: &str, tenant_id: &str) -> Result<Deposit, DbError> {
        let now = now_rfc3339();
        match self {
            Database::Sqlite(pool) => {
                sqlx::query(
                    "UPDATE deposits SET status = 'VERIFYING', updated_at = ? \
                     WHERE id = ? AND tenant_id = ? AND status IN ('CREATED', 'PENDING_PAYMENT')",
                )
                .bind(&now)
                .bind(id)
                .bind(tenant_id)
                .execute(pool)
                .await
                .map_err(map_sqlx)?;
            }
            Database::Postgres(pool) => {
                sqlx::query(
                    "UPDATE deposits SET status = 'VERIFYING', updated_at = $1 \
                     WHERE id = $2 AND tenant_id = $3 AND status IN ('CREATED', 'PENDING_PAYMENT')",
                )
                .bind(&now)
                .bind(id)
                .bind(tenant_id)
                .execute(pool)
                .await
                .map_err(map_sqlx)?;
            }
        }
        self.get_deposit(id, tenant_id)
            .await?
            .ok_or_else(|| DbError::Domain(DomainError::NotFound))
    }

    // --- withdrawals ---

    pub async fn create_withdrawal(
        &self,
        tenant_id: &str,
        user_id: &str,
        amount: i64,
        currency: &str,
    ) -> Result<Withdrawal, DbError> {
        check_asset(currency)?;
        if amount <= 0 {
            return Err(DomainError::InvalidConfig {
                field: "amount",
                reason: "must be positive".into(),
            }
            .into());
        }
        let id = Uuid::new_v4().to_string();
        let now = now_rfc3339();
        let period = crate::billing::current_period_ym();
        let limit = self.quota_limit(tenant_id, "withdrawals_count").await?;
        // Same transactional pattern as create_deposit (plan 02).
        match self {
            Database::Sqlite(pool) => {
                let mut tx = pool.begin().await.map_err(map_sqlx)?;
                let used = self
                    .bump_usage(tenant_id, &period, "withdrawals_count", 1, &mut tx)
                    .await?;
                if let Some(limit) = limit {
                    if used > limit {
                        tx.rollback().await.map_err(map_sqlx)?;
                        return Err(DomainError::QuotaExceeded {
                            metric: "withdrawals_count".into(),
                            limit,
                        }
                        .into());
                    }
                }
                sqlx::query(
                    "INSERT INTO withdrawals (id, user_id, tenant_id, status, amount, currency, created_at, updated_at) \
                     VALUES (?, ?, ?, 'REQUESTED', ?, ?, ?, ?)",
                )
                .bind(&id)
                .bind(user_id)
                .bind(tenant_id)
                .bind(amount)
                .bind(currency)
                .bind(&now)
                .bind(&now)
                .execute(&mut *tx)
                .await
                .map_err(map_sqlx)?;
                self.bump_usage(tenant_id, &period, "withdrawals_volume", amount, &mut tx)
                    .await?;
                tx.commit().await.map_err(map_sqlx)?;
            }
            Database::Postgres(pool) => {
                let mut tx = pool.begin().await.map_err(map_sqlx)?;
                let used = self
                    .bump_usage_pg(tenant_id, &period, "withdrawals_count", 1, &mut tx)
                    .await?;
                if let Some(limit) = limit {
                    if used > limit {
                        tx.rollback().await.map_err(map_sqlx)?;
                        return Err(DomainError::QuotaExceeded {
                            metric: "withdrawals_count".into(),
                            limit,
                        }
                        .into());
                    }
                }
                sqlx::query(
                    "INSERT INTO withdrawals (id, user_id, tenant_id, status, amount, currency, created_at, updated_at) \
                     VALUES ($1, $2, $3, 'REQUESTED', $4, $5, $6, $7)",
                )
                .bind(&id)
                .bind(user_id)
                .bind(tenant_id)
                .bind(amount)
                .bind(currency)
                .bind(&now)
                .bind(&now)
                .execute(&mut *tx)
                .await
                .map_err(map_sqlx)?;
                self.bump_usage_pg(tenant_id, &period, "withdrawals_volume", amount, &mut tx)
                    .await?;
                tx.commit().await.map_err(map_sqlx)?;
            }
        }
        self.get_withdrawal(&id, tenant_id)
            .await?
            .ok_or_else(|| DbError::Domain(DomainError::NotFound))
    }

    /// Read one withdrawal inside a tenant; another tenant's withdrawal
    /// reads as `None` (existence hidden).
    pub async fn get_withdrawal(
        &self,
        id: &str,
        tenant_id: &str,
    ) -> Result<Option<Withdrawal>, DbError> {
        const COLS: &str = "id, user_id, tenant_id, status, amount, currency, provider_id, subtransaction_id, settlement_id, ledger_id, created_at, updated_at";
        match self {
            Database::Sqlite(pool) => {
                let row = sqlx::query(&format!(
                    "SELECT {COLS} FROM withdrawals WHERE id = ? AND tenant_id = ?"
                ))
                .bind(id)
                .bind(tenant_id)
                .fetch_optional(pool)
                .await
                .map_err(map_sqlx)?;
                Ok(row.map(|r| r.to_withdrawal()))
            }
            Database::Postgres(pool) => {
                let row = sqlx::query(&format!(
                    "SELECT {COLS} FROM withdrawals WHERE id = $1 AND tenant_id = $2"
                ))
                .bind(id)
                .bind(tenant_id)
                .fetch_optional(pool)
                .await
                .map_err(map_sqlx)?;
                Ok(row.map(|r| r.to_withdrawal()))
            }
        }
    }

    /// Read one balance cell (0 when row missing).
    pub async fn wallet_balance_amount(
        &self,
        wallet_id: &str,
        asset: &str,
        bucket: Bucket,
    ) -> Result<i64, DbError> {
        let col = bucket.as_str();
        let v = match self {
            Database::Sqlite(pool) => sqlx::query_scalar::<_, i64>(&format!(
                "SELECT {col} FROM wallet_balances WHERE wallet_id = ? AND asset = ?"
            ))
            .bind(wallet_id)
            .bind(asset)
            .fetch_optional(pool)
            .await
            .map_err(map_sqlx)?,
            Database::Postgres(pool) => sqlx::query_scalar::<_, i64>(&format!(
                "SELECT {col} FROM wallet_balances WHERE wallet_id = $1 AND asset = $2"
            ))
            .bind(wallet_id)
            .bind(asset)
            .fetch_optional(pool)
            .await
            .map_err(map_sqlx)?,
        };
        Ok(v.unwrap_or(0))
    }

    async fn upsert_balance(
        &self,
        wallet_id: &str,
        asset: &str,
        available: i64,
        reserved: i64,
        locked: i64,
        pending: i64,
    ) -> Result<(), DbError> {
        match self {
            Database::Sqlite(pool) => {
                sqlx::query(
                    "INSERT INTO wallet_balances (wallet_id, asset, available, reserved, locked, pending) \
                     VALUES (?, ?, ?, ?, ?, ?) \
                     ON CONFLICT (wallet_id, asset) DO UPDATE SET \
                       available = excluded.available, reserved = excluded.reserved, \
                       locked = excluded.locked, pending = excluded.pending",
                )
                .bind(wallet_id)
                .bind(asset)
                .bind(available)
                .bind(reserved)
                .bind(locked)
                .bind(pending)
                .execute(pool)
                .await
                .map_err(map_sqlx)?;
            }
            Database::Postgres(pool) => {
                sqlx::query(
                    "INSERT INTO wallet_balances (wallet_id, asset, available, reserved, locked, pending) \
                     VALUES ($1, $2, $3, $4, $5, $6) \
                     ON CONFLICT (wallet_id, asset) DO UPDATE SET \
                       available = excluded.available, reserved = excluded.reserved, \
                       locked = excluded.locked, pending = excluded.pending",
                )
                .bind(wallet_id)
                .bind(asset)
                .bind(available)
                .bind(reserved)
                .bind(locked)
                .bind(pending)
                .execute(pool)
                .await
                .map_err(map_sqlx)?;
            }
        }
        Ok(())
    }
}

async fn apply_delta_sqlite(
    tx: &mut sqlx::Transaction<'_, sqlx::Sqlite>,
    account_id: &str,
    asset: &str,
    bucket: Bucket,
    delta: i64,
) -> Result<(), DbError> {
    if account_id == SYSTEM_TREASURY || bucket == Bucket::System {
        return Ok(());
    }
    let col = bucket.as_str();
    // Ensure row exists.
    sqlx::query(
        "INSERT OR IGNORE INTO wallet_balances (wallet_id, asset, available, reserved, locked, pending) \
         VALUES (?, ?, 0, 0, 0, 0)",
    )
    .bind(account_id)
    .bind(asset)
    .execute(&mut **tx)
    .await
    .map_err(map_sqlx)?;

    let sql = format!(
        "UPDATE wallet_balances SET {col} = {col} + ? WHERE wallet_id = ? AND asset = ? AND {col} + ? >= 0"
    );
    let affected = sqlx::query(&sql)
        .bind(delta)
        .bind(account_id)
        .bind(asset)
        .bind(delta)
        .execute(&mut **tx)
        .await
        .map_err(map_sqlx)?
        .rows_affected();
    if affected != 1 {
        return Err(DomainError::InsufficientFunds {
            need: delta.unsigned_abs() as i64,
            have: 0,
        }
        .into());
    }
    Ok(())
}

async fn apply_delta_pg(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    account_id: &str,
    asset: &str,
    bucket: Bucket,
    delta: i64,
) -> Result<(), DbError> {
    if account_id == SYSTEM_TREASURY || bucket == Bucket::System {
        return Ok(());
    }
    let col = bucket.as_str();
    sqlx::query(
        "INSERT INTO wallet_balances (wallet_id, asset, available, reserved, locked, pending) \
         VALUES ($1, $2, 0, 0, 0, 0) ON CONFLICT (wallet_id, asset) DO NOTHING",
    )
    .bind(account_id)
    .bind(asset)
    .execute(&mut **tx)
    .await
    .map_err(map_sqlx)?;

    let sql = format!(
        "UPDATE wallet_balances SET {col} = {col} + $1 WHERE wallet_id = $2 AND asset = $3 AND {col} + $1 >= 0"
    );
    let affected = sqlx::query(&sql)
        .bind(delta)
        .bind(account_id)
        .bind(asset)
        .execute(&mut **tx)
        .await
        .map_err(map_sqlx)?
        .rows_affected();
    if affected != 1 {
        return Err(DomainError::InsufficientFunds {
            need: delta.unsigned_abs() as i64,
            have: 0,
        }
        .into());
    }
    Ok(())
}
