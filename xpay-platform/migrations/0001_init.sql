-- Initial schema for the xPay platform (Phase 02 infrastructure skeleton).
-- Portable across SQLite and PostgreSQL: TEXT columns only, no engine-specific
-- defaults (e.g. CURRENT_TIMESTAMP defaults are not type-compatible on both).

CREATE TABLE outbox_events (
    id TEXT PRIMARY KEY NOT NULL,
    event_type TEXT NOT NULL,
    payload TEXT NOT NULL,
    created_at TEXT NOT NULL,
    published_at TEXT NULL
);

CREATE INDEX idx_outbox_events_published_at ON outbox_events (published_at);

CREATE TABLE idempotency_keys (
    key TEXT PRIMARY KEY NOT NULL,
    created_at TEXT NOT NULL
);
