# Requirements

| ID | Requirement | Phase |
| --- | --- | --- |
| AUD-01 | Inventory and index source. Verify existing API, schema and both AutoPeer manuals. Record gaps and owner decisions. | 00 |
| ARC-01 | Approve architecture, transaction boundary, state machines and versioned contracts. | 01 |
| INF-01 | Run the Rust API, worker and local infrastructure with health checks. | 02 |
| ID-01 | Activate users only with consistent wallets and authorized access. | 03 |
| FIN-01 | Post balanced, idempotent settlements with rebuildable projections. | 04 |
| PAY-01 | Verify provider payments, withdrawals and matching before settlement. | 05 |
| P2P-01 | Provide trading, escrow, deadlines and disputes with concurrency controls. | 06 |
| REF-01 | Enforce referral integrity, voluntary buyback and funded commissions. | 07 |
| POOL-01 | Reconcile credit allocations and authorized redemptions. | 08 |
| RND-01 | Isolate synthetic ZK research and sandbox game transactions. | 09 |
| WEB-01 | Deliver responsive customer workflows. | 10 |
| ADM-01 | Deliver authorized operator workflows and maker-checker controls. | 11 |
| QA-01 | Execute G01–G18 and browser E2E-001–030 with evidence. | 00–12 |
| UAT-01 | Deliver deployable UAT and reconcile results before readiness review. | 13 |
| SAAS-01 | Scope every tenant-owned row by `tenant_id` in a shared schema and prove no cross-tenant read or write. | 14 |
| SAAS-02 | Let owners create tenants, invite members and manage tenant-scoped roles. | 14 |
| SAAS-03 | Track a billing plan per tenant with usage metering and invoicing inputs. | 14 |
| SAAS-04 | Serve per-tenant white-label settings and custom domains. | 14 |
