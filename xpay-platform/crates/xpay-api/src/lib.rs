//! Axum HTTP API for the xPay platform.
//!
//! Phase 02: `GET /health`, `GET /ready`.
//! Phase 03: auth + RBAC, deposits/withdrawals (openapi), GraphQL queries,
//! SSE event stream.

pub mod auth;
pub mod billing;
pub mod mailer;
pub mod risk;
pub mod routes;
pub mod tenancy;

pub use auth::{app, app_with_mailer, app_with_resolver, AppState};
