//! Ledger, settlement and payment-resource domain types.
//!
//! Amounts are **integer atomic units** (D02 pending: synthetic assets only).
//! Settlement is the sole posting boundary (ADR-0001).

use serde::{Deserialize, Serialize};

/// System account that absorbs the counter-leg of every balanced posting.
pub const SYSTEM_TREASURY: &str = "system:treasury";

/// Wallet projection buckets (MASTER-PROMPT §8).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Bucket {
    Available,
    Reserved,
    Locked,
    Pending,
    System,
}

impl Bucket {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Available => "available",
            Self::Reserved => "reserved",
            Self::Locked => "locked",
            Self::Pending => "pending",
            Self::System => "system",
        }
    }

    pub fn parse(raw: &str) -> Option<Self> {
        match raw {
            "available" => Some(Self::Available),
            "reserved" => Some(Self::Reserved),
            "locked" => Some(Self::Locked),
            "pending" => Some(Self::Pending),
            "system" => Some(Self::System),
            _ => None,
        }
    }
}

/// One append-only ledger entry (signed `delta` in atomic units).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LedgerEntry {
    pub id: String,
    pub settlement_id: String,
    pub ledger_id: String,
    pub asset: String,
    pub account_id: String,
    pub bucket: String,
    pub delta: i64,
    pub entry_type: String,
    pub reverses_entry_id: Option<String>,
    pub user_id: Option<String>,
    /// Tenant the posting ran in (D10 shared-schema tenancy).
    pub tenant_id: String,
    pub created_at: String,
}

/// One leg of a settlement command: which wallet/bucket moves how much.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SettlementLeg {
    /// Wallet id, or `system:treasury`.
    pub account_id: String,
    /// Owning user (None for system accounts).
    pub user_id: Option<String>,
    pub asset: String,
    pub bucket: Bucket,
    /// Signed atomic units; sum of legs per asset must be 0.
    pub delta: i64,
}

/// A settlement command (validated then posted atomically by settlement).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SettlementCommand {
    /// Client-supplied idempotency key (R1/R2).
    pub idempotency_key: String,
    /// `deposit_credit` | `withdrawal_debit` | `adjustment` | `reversal`
    pub command_type: String,
    pub legs: Vec<SettlementLeg>,
    /// Optional correlation id (EVENT-CATALOG envelope).
    pub correlation_id: Option<String>,
    /// Outbox event type emitted on success (e.g. `settlement.posted`).
    pub event_type: String,
    /// Extra JSON merged into the outbox payload.
    pub meta: serde_json::Value,
}

/// Outcome stored for idempotent replay.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SettlementOutcome {
    pub settlement_id: String,
    pub ledger_id: String,
    pub status: String,
    /// True when this call performed the first posting.
    pub first_post: bool,
    pub entry_ids: Vec<String>,
}

/// Deposit resource (MASTER-PROMPT §10).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Deposit {
    pub id: String,
    pub user_id: String,
    /// Tenant the deposit belongs to (D10 shared-schema tenancy).
    pub tenant_id: String,
    pub status: String,
    pub reference: String,
    pub amount: i64,
    pub currency: String,
    pub provider_id: Option<String>,
    pub subtransaction_id: Option<String>,
    pub settlement_id: Option<String>,
    pub ledger_id: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

/// Withdrawal resource (MASTER-PROMPT §11).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Withdrawal {
    pub id: String,
    pub user_id: String,
    /// Tenant the withdrawal belongs to (D10 shared-schema tenancy).
    pub tenant_id: String,
    pub status: String,
    pub amount: i64,
    pub currency: String,
    pub provider_id: Option<String>,
    pub subtransaction_id: Option<String>,
    pub settlement_id: Option<String>,
    pub ledger_id: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

/// Validate that legs balance per asset (sum of deltas == 0 for each asset).
pub fn legs_balance(legs: &[SettlementLeg]) -> Result<(), crate::DomainError> {
    use std::collections::BTreeMap;
    let mut sums: BTreeMap<&str, i64> = BTreeMap::new();
    for leg in legs {
        *sums.entry(leg.asset.as_str()).or_insert(0) += leg.delta;
    }
    for (asset, sum) in sums {
        if sum != 0 {
            return Err(crate::DomainError::InvalidConfig {
                field: "legs",
                reason: format!("asset {asset} legs sum to {sum}, expected 0"),
            });
        }
    }
    if legs.is_empty() {
        return Err(crate::DomainError::InvalidConfig {
            field: "legs",
            reason: "at least one leg required".into(),
        });
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn leg(account: &str, asset: &str, delta: i64) -> SettlementLeg {
        SettlementLeg {
            account_id: account.into(),
            user_id: None,
            asset: asset.into(),
            bucket: Bucket::Available,
            delta,
        }
    }

    #[test]
    fn balanced_legs_ok() {
        let legs = vec![leg("w1", "USDS", 100), leg(SYSTEM_TREASURY, "USDS", -100)];
        assert!(legs_balance(&legs).is_ok());
    }

    #[test]
    fn unbalanced_legs_rejected() {
        let legs = vec![leg("w1", "USDS", 100)];
        assert!(legs_balance(&legs).is_err());
    }

    #[test]
    fn empty_legs_rejected() {
        assert!(legs_balance(&[]).is_err());
    }
}
