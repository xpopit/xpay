-- Phase 03/04 financial core: append-only ledger, settlements, deposit and
-- withdrawal resources. Portable SQLite + PostgreSQL: TEXT/INTEGER only.
-- Amounts are integer atomic units (D02 pending: synthetic assets only).

-- One row per settlement command outcome. UNIQUE(idempotency_key) is the
-- replay guarantee: the second submit returns the stored result, never a
-- second posting (MASTER-PROMPT §25; ADR-0001).
CREATE TABLE settlements (
    id TEXT PRIMARY KEY NOT NULL,
    idempotency_key TEXT NOT NULL,
    -- deposit_credit | withdrawal_debit | adjustment | reversal
    command_type TEXT NOT NULL,
    -- posted | rejected
    status TEXT NOT NULL,
    -- JSON: original command (conflict detection on key reuse with
    -- different payload)
    request_json TEXT NOT NULL,
    -- JSON: stored outcome returned on replay
    result_json TEXT NOT NULL,
    created_at TEXT NOT NULL
);

CREATE UNIQUE INDEX uq_settlements_idempotency_key ON settlements (idempotency_key);

-- Append-only balanced ledger. For each (settlement_id, asset) the SUM(delta)
-- must be 0. Wallet-side deltas move projection buckets; the system treasury
-- account absorbs the counter-leg (issuer/liability side, may be negative).
CREATE TABLE ledger_entries (
    id TEXT PRIMARY KEY NOT NULL,
    settlement_id TEXT NOT NULL,
    -- ledger id shared by all entries of one posting (§9)
    ledger_id TEXT NOT NULL,
    asset TEXT NOT NULL,
    -- wallet_id of the owner wallet, or 'system:treasury'
    account_id TEXT NOT NULL,
    -- available | reserved | locked | pending | system
    bucket TEXT NOT NULL,
    -- signed atomic units
    delta BIGINT NOT NULL,
    -- post | reversal
    entry_type TEXT NOT NULL,
    -- for compensating entries: the entry being reversed
    reverses_entry_id TEXT NULL,
    -- user id for ownership filters on statements
    user_id TEXT NULL,
    created_at TEXT NOT NULL
);

CREATE INDEX idx_ledger_settlement ON ledger_entries (settlement_id);
CREATE INDEX idx_ledger_user_asset ON ledger_entries (user_id, asset);
CREATE INDEX idx_ledger_account ON ledger_entries (account_id, asset);

-- Deposit resource (MASTER-PROMPT §10). Payment verification is D01-gated;
-- this table stores the resource lifecycle skeleton only.
CREATE TABLE deposits (
    id TEXT PRIMARY KEY NOT NULL,
    user_id TEXT NOT NULL,
    status TEXT NOT NULL,
    reference TEXT NOT NULL,
    amount BIGINT NOT NULL CHECK (amount > 0),
    currency TEXT NOT NULL,
    provider_id TEXT NULL,
    subtransaction_id TEXT NULL,
    settlement_id TEXT NULL,
    ledger_id TEXT NULL,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

CREATE UNIQUE INDEX uq_deposits_reference ON deposits (reference);
CREATE INDEX idx_deposits_user ON deposits (user_id);

-- Withdrawal resource (MASTER-PROMPT §11). Status value set is free-form
-- until STATE-MACHINES closes it (openapi.yaml says the same).
CREATE TABLE withdrawals (
    id TEXT PRIMARY KEY NOT NULL,
    user_id TEXT NOT NULL,
    status TEXT NOT NULL,
    amount BIGINT NOT NULL CHECK (amount > 0),
    currency TEXT NOT NULL,
    provider_id TEXT NULL,
    subtransaction_id TEXT NULL,
    settlement_id TEXT NULL,
    ledger_id TEXT NULL,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

CREATE INDEX idx_withdrawals_user ON withdrawals (user_id);

-- Consumer-side durable dedup (ADR-0001: persist dedup before ack).
-- A redelivered event id is a no-op against this table.
CREATE TABLE consumer_events (
    consumer TEXT NOT NULL,
    event_id TEXT NOT NULL,
    processed_at TEXT NOT NULL,
    PRIMARY KEY (consumer, event_id)
);

-- Outbox claim columns for two-poller safety (AC-DB-04 / db_outbox_poll).
-- published_at already exists from 0001; add claim metadata.
ALTER TABLE outbox_events ADD COLUMN claimed_at TEXT NULL;
ALTER TABLE outbox_events ADD COLUMN claim_token TEXT NULL;
