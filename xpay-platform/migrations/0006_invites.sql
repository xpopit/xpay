-- Phase 14 plan 05: tenant invite tokens (invite-link pattern).
-- Only the SHA-256 hash is stored; the raw token is returned once to the
-- inviter. System e-mail/SMS delivery is a later, owner-decided channel —
-- the API seam is InviteNotifier in xpay-api.

CREATE TABLE tenant_invites (
    id TEXT PRIMARY KEY NOT NULL,
    tenant_id TEXT NOT NULL,
    email TEXT NOT NULL,
    -- owner | admin | member (tenant role granted on accept)
    role TEXT NOT NULL,
    token_hash TEXT NOT NULL,
    invited_by TEXT NOT NULL,
    -- pending | accepted | revoked  (expired is derived from expires_at)
    status TEXT NOT NULL,
    expires_at TEXT NOT NULL,
    created_at TEXT NOT NULL,
    accepted_at TEXT NULL,
    accepted_user_id TEXT NULL
);

CREATE UNIQUE INDEX uq_tenant_invites_token_hash ON tenant_invites (token_hash);
-- At most one *pending* invite per (tenant, e-mail); accepted/revoked rows
-- stay queryable. Partial indexes are valid on SQLite and PostgreSQL.
CREATE UNIQUE INDEX uq_tenant_invites_pending
    ON tenant_invites (tenant_id, email) WHERE status = 'pending';
CREATE INDEX idx_tenant_invites_tenant_status ON tenant_invites (tenant_id, status);
CREATE INDEX idx_tenant_invites_email ON tenant_invites (email);
