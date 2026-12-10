//! Identity domain types: roles, permissions, user/wallet status.
//!
//! Pure logic only — no I/O. Role names match the Phase 03 acceptance set:
//! `customer`, `operator`, `finance`, `auditor`.

use serde::{Deserialize, Serialize};

/// Platform roles for RBAC (Phase 03).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Role {
    Customer,
    Operator,
    Finance,
    Auditor,
}

impl Role {
    /// Parse a role from its canonical string form.
    pub fn parse(raw: &str) -> Option<Self> {
        match raw {
            "customer" => Some(Self::Customer),
            "operator" => Some(Self::Operator),
            "finance" => Some(Self::Finance),
            "auditor" => Some(Self::Auditor),
            _ => None,
        }
    }

    /// Canonical string form (matches the `users.role` column).
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Customer => "customer",
            Self::Operator => "operator",
            Self::Finance => "finance",
            Self::Auditor => "auditor",
        }
    }
}

/// Coarse user lifecycle status (Phase 03).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum UserStatus {
    PendingConfirmation,
    Confirmed,
    Active,
    Frozen,
}

impl UserStatus {
    pub fn parse(raw: &str) -> Option<Self> {
        match raw {
            "pending_confirmation" => Some(Self::PendingConfirmation),
            "confirmed" => Some(Self::Confirmed),
            "active" => Some(Self::Active),
            "frozen" => Some(Self::Frozen),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::PendingConfirmation => "pending_confirmation",
            Self::Confirmed => "confirmed",
            Self::Active => "active",
            Self::Frozen => "frozen",
        }
    }

    /// Whether login and activation are allowed in this status.
    pub fn can_login(self) -> bool {
        matches!(self, Self::Active)
    }

    /// Whether the activate command may transition this status.
    pub fn can_activate(self) -> bool {
        matches!(self, Self::Confirmed | Self::Active)
    }
}

/// Coarse wallet status.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WalletStatus {
    Active,
    Frozen,
}

impl WalletStatus {
    pub fn parse(raw: &str) -> Option<Self> {
        match raw {
            "active" => Some(Self::Active),
            "frozen" => Some(Self::Frozen),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Active => "active",
            Self::Frozen => "frozen",
        }
    }
}

/// RBAC permissions checked at the API boundary (object-level rules are
/// applied in addition to these role grants).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Permission {
    /// Read own profile (`GET /me`).
    UserSelfRead,
    /// Read own wallet balances.
    WalletSelfRead,
    /// Read another user's wallet (operator/finance/auditor only).
    WalletOtherRead,
    /// List users in the admin view (operator/auditor).
    UserAdminRead,
    /// Mutate another user's account state (operator only — not auditor,
    /// not finance, not customer).
    UserAdminWrite,
    /// Payment/finance operations (finance only).
    FinanceOps,
    /// Read audit-oriented cross-account views (auditor only).
    AuditRead,
}

impl Role {
    /// Whether this role holds `permission` (role-level grant only).
    pub fn has(self, permission: Permission) -> bool {
        use Permission::*;
        match self {
            Self::Customer => matches!(permission, UserSelfRead | WalletSelfRead),
            Self::Operator => matches!(
                permission,
                UserSelfRead | WalletSelfRead | WalletOtherRead | UserAdminRead | UserAdminWrite
            ),
            Self::Finance => matches!(
                permission,
                UserSelfRead | WalletSelfRead | WalletOtherRead | FinanceOps
            ),
            Self::Auditor => matches!(
                permission,
                UserSelfRead | WalletSelfRead | WalletOtherRead | UserAdminRead | AuditRead
            ),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn role_parse_roundtrip() {
        for raw in ["customer", "operator", "finance", "auditor"] {
            let role = Role::parse(raw).expect("known role");
            assert_eq!(role.as_str(), raw);
        }
        assert!(Role::parse("admin").is_none());
        assert!(Role::parse("root").is_none());
    }

    #[test]
    fn customer_cannot_cross_accounts_or_admin() {
        let c = Role::Customer;
        assert!(c.has(Permission::UserSelfRead));
        assert!(c.has(Permission::WalletSelfRead));
        assert!(!c.has(Permission::WalletOtherRead));
        assert!(!c.has(Permission::UserAdminRead));
        assert!(!c.has(Permission::UserAdminWrite));
        assert!(!c.has(Permission::FinanceOps));
        assert!(!c.has(Permission::AuditRead));
    }

    #[test]
    fn operator_can_admin_write_but_not_finance_or_audit_only() {
        let o = Role::Operator;
        assert!(o.has(Permission::UserAdminWrite));
        assert!(o.has(Permission::UserAdminRead));
        assert!(!o.has(Permission::FinanceOps));
        assert!(!o.has(Permission::AuditRead));
    }

    #[test]
    fn finance_has_payment_ops_but_not_admin_write() {
        let f = Role::Finance;
        assert!(f.has(Permission::FinanceOps));
        assert!(!f.has(Permission::UserAdminWrite));
        assert!(!f.has(Permission::UserAdminRead));
    }

    #[test]
    fn auditor_is_read_only() {
        let a = Role::Auditor;
        assert!(a.has(Permission::AuditRead));
        assert!(a.has(Permission::UserAdminRead));
        assert!(!a.has(Permission::UserAdminWrite));
        assert!(!a.has(Permission::FinanceOps));
    }

    #[test]
    fn status_gates_login_and_activation() {
        assert!(!UserStatus::PendingConfirmation.can_login());
        assert!(!UserStatus::Confirmed.can_login());
        assert!(UserStatus::Active.can_login());
        assert!(!UserStatus::Frozen.can_login());

        assert!(!UserStatus::PendingConfirmation.can_activate());
        assert!(UserStatus::Confirmed.can_activate());
        assert!(UserStatus::Active.can_activate());
        assert!(!UserStatus::Frozen.can_activate());
    }
}
