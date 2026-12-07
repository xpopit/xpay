-- Phase 03 Identity: users, confirmation/activation tokens, wallets.
-- Portable across SQLite and PostgreSQL: TEXT columns only, no engine-specific
-- defaults. Wallet balances use integer atomic units (D02 pending: synthetic
-- asset codes only — no real-currency policy yet).

CREATE TABLE users (
    id TEXT PRIMARY KEY NOT NULL,
    email TEXT NOT NULL,
    password_hash TEXT NOT NULL,
    display_name TEXT NULL,
    -- pending_confirmation | confirmed | active | frozen
    status TEXT NOT NULL,
    -- customer | operator | finance | auditor
    role TEXT NOT NULL,
    created_at TEXT NOT NULL,
    confirmed_at TEXT NULL,
    activated_at TEXT NULL
);

CREATE UNIQUE INDEX uq_users_email ON users (email);
CREATE INDEX idx_users_role ON users (role);
CREATE INDEX idx_users_status ON users (status);

-- Opaque tokens for register-confirm and activate flows. Stored hashed.
CREATE TABLE auth_tokens (
    token_hash TEXT PRIMARY KEY NOT NULL,
    user_id TEXT NOT NULL,
    -- confirm | activate
    purpose TEXT NOT NULL,
    expires_at TEXT NOT NULL,
    consumed_at TEXT NULL,
    created_at TEXT NOT NULL
);

CREATE INDEX idx_auth_tokens_user_purpose ON auth_tokens (user_id, purpose);

-- One wallet per user (UNIQUE is the activation idempotency guarantee:
-- retry activation must return this same row, never a second wallet).
CREATE TABLE wallets (
    id TEXT PRIMARY KEY NOT NULL,
    user_id TEXT NOT NULL,
    -- active | frozen
    status TEXT NOT NULL,
    created_at TEXT NOT NULL
);

CREATE UNIQUE INDEX uq_wallets_user_id ON wallets (user_id);

-- Integer atomic units per (wallet, synthetic asset). D02 pending: asset
-- codes here are synthetic demo codes only (e.g. USDS, THBS), never a claim
-- about approved currencies or precision.
CREATE TABLE wallet_balances (
    wallet_id TEXT NOT NULL,
    asset TEXT NOT NULL,
    available BIGINT NOT NULL DEFAULT 0,
    reserved BIGINT NOT NULL DEFAULT 0,
    locked BIGINT NOT NULL DEFAULT 0,
    pending BIGINT NOT NULL DEFAULT 0,
    PRIMARY KEY (wallet_id, asset),
    CHECK (available >= 0),
    CHECK (reserved >= 0),
    CHECK (locked >= 0),
    CHECK (pending >= 0)
);

-- Refresh-token family for login sessions (rotation is API-layer; storage
-- keeps family id so reuse detection can revoke the whole family).
CREATE TABLE refresh_tokens (
    token_hash TEXT PRIMARY KEY NOT NULL,
    user_id TEXT NOT NULL,
    family_id TEXT NOT NULL,
    expires_at TEXT NOT NULL,
    revoked_at TEXT NULL,
    created_at TEXT NOT NULL
);

CREATE INDEX idx_refresh_tokens_user ON refresh_tokens (user_id);
CREATE INDEX idx_refresh_tokens_family ON refresh_tokens (family_id);
