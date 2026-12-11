//! Pure domain types for the xPay platform.
//!
//! This crate is intentionally free of I/O: no database drivers, no HTTP,
//! no runtime configuration loading beyond plain environment lookups passed
//! in as functions.

pub mod config;
pub mod error;
pub mod identity;
pub mod ledger;
pub mod mfa;
pub mod outbox;

pub use config::{Config, LogFormat};
pub use error::DomainError;
pub use identity::{Permission, Role, UserStatus, WalletStatus};
pub use ledger::{
    legs_balance, Bucket, Deposit, LedgerEntry, SettlementCommand, SettlementLeg,
    SettlementOutcome, Withdrawal, SYSTEM_TREASURY,
};
pub use mfa::{base32_encode, generate_secret, otpauth_uri, totp_at, verify_totp};
pub use outbox::{IdempotencyKey, OutboxEvent};
