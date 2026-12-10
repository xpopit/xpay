//! Axum HTTP API for the xPay platform.
//!
//! Phase 02: `GET /health`, `GET /ready`.
//! Phase 03: auth + RBAC, deposits/withdrawals (openapi), GraphQL queries,
//! SSE event stream.

pub mod auth;
pub mod routes;

pub use auth::{app, AppState};
