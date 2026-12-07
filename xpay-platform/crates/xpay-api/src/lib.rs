//! Axum HTTP API for the xPay platform.
//!
//! Phase 02: `GET /health`, `GET /ready`.
//! Phase 03: auth register/confirm/activate/login/refresh, RBAC-guarded
//! `/me`, `/wallets/:id`, `/admin/users`.

pub mod auth;

pub use auth::{app, AppState};
