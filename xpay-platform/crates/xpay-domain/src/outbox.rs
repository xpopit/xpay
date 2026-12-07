use serde::{Deserialize, Serialize};

/// A row of the `outbox_events` table: the committed event record the worker
/// polls. Column types mirror `migrations/0001_init.sql` (all TEXT).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OutboxEvent {
    pub id: String,
    pub event_type: String,
    /// Raw JSON payload stored as TEXT.
    pub payload: String,
    pub created_at: String,
    pub published_at: Option<String>,
}

/// A row of the `idempotency_keys` table.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct IdempotencyKey {
    pub key: String,
    pub created_at: String,
}
