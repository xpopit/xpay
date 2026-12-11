-- Phase 14 Multi-tenant SaaS (owner decision D10, 2026-12-10): shared-schema
-- tenancy. Every tenant-owned row carries tenant_id; enforcement happens at
-- the query/API layer (no schema-per-tenant, no database-per-tenant).
-- Portable SQLite + PostgreSQL: TEXT only, `||` string concat and
-- ALTER TABLE ADD COLUMN with a constant DEFAULT are valid on both engines.

CREATE TABLE tenants (
    id TEXT PRIMARY KEY NOT NULL,
    slug TEXT NOT NULL,
    name TEXT NOT NULL,
    -- active | suspended
    status TEXT NOT NULL,
    -- billing plan; free until the D10 plan catalog lands (14-02)
    plan TEXT NOT NULL DEFAULT 'free',
    -- white-label settings JSON (logo, theme, colors); API lands in 14-03
    settings_json TEXT NOT NULL DEFAULT '{}',
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

CREATE UNIQUE INDEX uq_tenants_slug ON tenants (slug);
CREATE INDEX idx_tenants_status ON tenants (status);

-- Membership joins users (global) to tenants. Tenant role is scoped to the
-- tenant; platform RBAC stays on users.role.
CREATE TABLE tenant_members (
    tenant_id TEXT NOT NULL,
    user_id TEXT NOT NULL,
    -- owner | admin | member
    role TEXT NOT NULL,
    -- invited | active | suspended
    status TEXT NOT NULL,
    created_at TEXT NOT NULL,
    PRIMARY KEY (tenant_id, user_id)
);

CREATE INDEX idx_tenant_members_user ON tenant_members (user_id);
CREATE INDEX idx_tenant_members_tenant_status ON tenant_members (tenant_id, status);

-- White-label custom domains (schema placeholder until the 14-03
-- verification design, a D10 open sub-item).
CREATE TABLE tenant_domains (
    domain TEXT PRIMARY KEY NOT NULL,
    tenant_id TEXT NOT NULL,
    verified_at TEXT NULL,
    created_at TEXT NOT NULL
);

CREATE INDEX idx_tenant_domains_tenant ON tenant_domains (tenant_id);

-- Bootstrap system tenant: owns pre-tenancy rows that have no user to
-- attribute (settlement command log, treasury legs). No API path can add a
-- member to it, so these rows stay invisible through tenant-scoped reads.
INSERT INTO tenants (id, slug, name, status, plan, settings_json, created_at, updated_at)
VALUES ('system', 'system', 'System', 'active', 'free', '{}', '1970-01-01T00:00:00Z', '1970-01-01T00:00:00Z');

-- Tenant-owned rows gain tenant_id. The constant DEFAULT keeps ALTER
-- portable and safe on populated demo databases; the backfill below
-- re-attributes user-owned rows to personal tenants immediately after.
ALTER TABLE wallets ADD COLUMN tenant_id TEXT NOT NULL DEFAULT 'system';
ALTER TABLE deposits ADD COLUMN tenant_id TEXT NOT NULL DEFAULT 'system';
ALTER TABLE withdrawals ADD COLUMN tenant_id TEXT NOT NULL DEFAULT 'system';
ALTER TABLE settlements ADD COLUMN tenant_id TEXT NOT NULL DEFAULT 'system';
ALTER TABLE ledger_entries ADD COLUMN tenant_id TEXT NOT NULL DEFAULT 'system';

-- Backfill (no-ops on a fresh database where users is empty): every
-- existing user gets the same personal tenant activation now creates —
-- id/slug 't_' || user_id, owner membership — and their rows move into it.
-- Settlement command rows keep 'system' (no user_id to attribute); wallet
-- legs of their postings are re-attributed through ledger_entries.user_id.
INSERT INTO tenants (id, slug, name, status, plan, settings_json, created_at, updated_at)
SELECT 't_' || id, 't_' || id, COALESCE(display_name, email), 'active', 'free', '{}', created_at, created_at
FROM users;

INSERT INTO tenant_members (tenant_id, user_id, role, status, created_at)
SELECT 't_' || id, id, 'owner', 'active', created_at FROM users;

UPDATE wallets SET tenant_id = 't_' || user_id;
UPDATE deposits SET tenant_id = 't_' || user_id;
UPDATE withdrawals SET tenant_id = 't_' || user_id;
UPDATE ledger_entries SET tenant_id = 't_' || user_id WHERE user_id IS NOT NULL;
