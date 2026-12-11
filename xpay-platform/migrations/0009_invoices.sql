-- Phase 14 plan 06: demo invoice issuance (D06 PARTIAL approval 2026-12-11 —
-- documents only: no payment link, no capture; full D06 stays open).

CREATE TABLE invoices (
    id TEXT PRIMARY KEY NOT NULL,
    tenant_id TEXT NOT NULL,
    -- INV-YYYYMM-<8 hex> — globally unique (human-facing reference).
    invoice_number TEXT NOT NULL,
    -- Billing period the invoice snapshots (YYYY-MM).
    period_ym TEXT NOT NULL,
    plan TEXT NOT NULL,
    -- draft | issued | paid | void
    status TEXT NOT NULL,
    currency TEXT NOT NULL DEFAULT 'THB',
    total_satang BIGINT NOT NULL,
    -- JSON snapshot of line items at creation time (never re-derived).
    lines_json TEXT NOT NULL,
    created_by TEXT NOT NULL,
    created_at TEXT NOT NULL,
    issued_at TEXT NULL,
    paid_at TEXT NULL,
    -- Manual demo marking only — never a payment processor reference.
    paid_manual_by TEXT NULL,
    notes TEXT NULL
);

CREATE UNIQUE INDEX uq_invoices_number ON invoices (invoice_number);
-- One live invoice per tenant per period; voided rows may coexist.
CREATE UNIQUE INDEX uq_invoices_tenant_period_live
    ON invoices (tenant_id, period_ym) WHERE status != 'void';
CREATE INDEX idx_invoices_tenant ON invoices (tenant_id, created_at);
