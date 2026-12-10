-- Phase 14 plans 02/03: billing metering, plan-change audit, and the
-- custom-domain verification token. Portable SQLite + PostgreSQL: TEXT/
-- INTEGER only; the UPSERT used by billing_usage is valid on both engines.

-- Usage counters per tenant per calendar month (period_ym = 'YYYY-MM').
-- value is a plain counter/sum; quota enforcement reads the tenant's plan.
CREATE TABLE billing_usage (
    tenant_id TEXT NOT NULL,
    period_ym TEXT NOT NULL,
    metric TEXT NOT NULL,
    value BIGINT NOT NULL DEFAULT 0,
    PRIMARY KEY (tenant_id, period_ym, metric)
);

CREATE INDEX idx_billing_usage_period ON billing_usage (period_ym);

-- Audit trail for plan changes (who changed what, when). Prices and tiers
-- are the D10 provisional catalog until the owner confirms them.
CREATE TABLE billing_plan_changes (
    id TEXT PRIMARY KEY NOT NULL,
    tenant_id TEXT NOT NULL,
    from_plan TEXT NULL,
    to_plan TEXT NOT NULL,
    changed_by TEXT NOT NULL,
    created_at TEXT NOT NULL
);

CREATE INDEX idx_billing_plan_changes_tenant ON billing_plan_changes (tenant_id, created_at);

-- White-label custom domains (14-03): per-domain verification token issued
-- at create time; the tenant publishes it as a DNS TXT record.
ALTER TABLE tenant_domains ADD COLUMN verification_token TEXT NOT NULL DEFAULT '';
