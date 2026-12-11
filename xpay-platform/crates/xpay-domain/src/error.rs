use thiserror::Error;

/// Errors produced by pure domain logic (configuration parsing, validation).
#[derive(Debug, Error, PartialEq, Eq)]
pub enum DomainError {
    #[error("invalid configuration for {field}: {reason}")]
    InvalidConfig { field: &'static str, reason: String },

    #[error("invalid email: {0}")]
    InvalidEmail(String),

    #[error("password does not meet minimum length")]
    WeakPassword,

    #[error("unknown role: {0}")]
    UnknownRole(String),

    #[error("user is not in a state that allows this operation")]
    InvalidUserState,

    #[error("token is invalid, expired, or already used")]
    InvalidToken,

    #[error("object not found or not visible to the caller")]
    NotFound,

    #[error("permission denied")]
    PermissionDenied,

    #[error("insufficient funds: need {need} have {have}")]
    InsufficientFunds { need: i64, have: i64 },

    #[error("ledger legs do not balance")]
    UnbalancedLedger,

    #[error("idempotency key reused with a different payload")]
    IdempotencyConflict,

    #[error("unsupported asset: {0}")]
    UnsupportedAsset(String),

    #[error("plan quota exceeded for {metric}: limit {limit}")]
    QuotaExceeded { metric: String, limit: i64 },

    #[error("cannot remove the last owner of a tenant")]
    LastOwner,
}
