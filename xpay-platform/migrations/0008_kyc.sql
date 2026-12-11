-- Phase 03 slice 4: KYC/risk queue + audited freeze/recovery (03-01-PLAN).
-- TEST-DATA ONLY while D06 is open: no identity documents are stored or
-- verified — kyc_status records a review workflow state, and every
-- important status change lands in risk_events with actor + reason
-- (maker-checker evidence).

ALTER TABLE users ADD COLUMN kyc_status TEXT NOT NULL DEFAULT 'unsubmitted';
-- unsubmitted | pending | approved | rejected

-- Audit trail for KYC decisions and freeze/recovery (the maker-checker
-- record): who changed what, from/to, why, when, inside which tenant.
CREATE TABLE risk_events (
    id TEXT PRIMARY KEY NOT NULL,
    tenant_id TEXT NOT NULL,
    user_id TEXT NOT NULL,
    -- kyc_submit | kyc_decision | freeze | unfreeze
    action TEXT NOT NULL,
    from_status TEXT NULL,
    to_status TEXT NULL,
    reason TEXT NOT NULL,
    actor_user_id TEXT NOT NULL,
    created_at TEXT NOT NULL
);

CREATE INDEX idx_risk_events_tenant ON risk_events (tenant_id, created_at);
CREATE INDEX idx_risk_events_user ON risk_events (user_id, created_at);
CREATE INDEX idx_users_kyc_status ON users (kyc_status);
