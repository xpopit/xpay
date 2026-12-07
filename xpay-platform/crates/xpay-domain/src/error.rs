use thiserror::Error;

/// Errors produced by pure domain logic (configuration parsing, validation).
#[derive(Debug, Error, PartialEq, Eq)]
pub enum DomainError {
    #[error("invalid configuration for {field}: {reason}")]
    InvalidConfig { field: &'static str, reason: String },
}
