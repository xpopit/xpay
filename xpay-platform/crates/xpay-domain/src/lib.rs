//! Pure domain types for the xPay platform.
//!
//! This crate is intentionally free of I/O: no database drivers, no HTTP,
//! no runtime configuration loading beyond plain environment lookups passed
//! in as functions.

pub mod config;
pub mod error;
pub mod identity;
pub mod outbox;

pub use config::{Config, LogFormat};
pub use error::DomainError;
pub use identity::{Permission, Role, UserStatus, WalletStatus};
pub use outbox::{IdempotencyKey, OutboxEvent};
