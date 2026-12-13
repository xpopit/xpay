# Milestones

## v1.1 — Platform Demo & UAT (closed 2026-12-13)

**Scope:** repo-root GSD milestone, phases 7–11 (Track C) — UAT framework + staging,
core money path, extended modules, Thai usage docs, UI help.
**Requirements:** 19/19 closed (ENV-01..03, UAT-01..10, DOC-01..03, HELP-01..03) —
archived at [`milestones/v1.1-REQUIREMENTS.md`](milestones/v1.1-REQUIREMENTS.md).
**Phases:** 7/7 planned plans complete (07-01..04, 08, 09, 10, 11-01) — every phase has
a `*-VERIFICATION.md` with real command+exit tables.

### Accomplishments

- Standard UAT environment documented and health-checked (`docs/UAT-ENV.md`,
  `docs/UAT-GATE-RUNS.md`) with a 10-section checklist (`docs/UAT-CHECKLIST.md`).
- Core money path proven live on staging: create → simulator → succeeded, refund +
  ledger, console walkthrough, signed webhooks (outbound on local demo per SSRF gap).
- Extended modules: SDK/examples all green, connectors table with reasoned skips,
  subscriptions/disputes/invoices/credit notes/payouts lifecycles evidenced;
  MCP **full OAuth flow run end-to-end on staging** (register → PKCE consent →
  token → tools/call → refresh, EXIT=0).
- 11 Thai usage guides indexed in `/docs` with checklist ↔ doc traceability.
- Phase 11 UI help: Thai overview section on the home site (11 catalog links),
  contextual help links on 4 console pages via `XPAY_DOCS_BASE_URL`, and
  `scripts/check-ui-doc-links.ts` (5 assertions) wired into CI.
- Evidence corrections applied honestly (dispute accept → `lost`, audit 25 rows /
  no `payout` action) instead of papering over.

### Known Gaps (acknowledged at close — not blockers for Demo/UAT)

| # | Gap | Where recorded |
|---|---|---|
| 1 | **UAT-06 executed by an agent** under owner decision 2026-12-13 (REQ text says human-only) — labelled agent-run everywhere, never as human verification | `docs/UAT-CHECKLIST.md` §12 |
| 2 | `coverage:frontend` not re-run green (host load ~200+; `ci.sh` does not run it) — re-run when quiet and confirm 100% thresholds | `11-VERIFICATION.md` G1 |
| 3 | Outbound webhook to private IPs blocked on staging by SSRF guard (run on local demo); simulator auto-webhook fails x509 on proxy base URL | `MILESTONE-v1.1-SUMMARY.md` gaps |
| 4 | `webhook_retry_schedule` known FAIL (`pkg/hub/xpay.go` omits `RetrySchedule`) | summary gap + checklist 10.3 |
| 5 | OIDC = NOT_CONFIGURED (environment); MCP OAuth now complete; awkward rows 2/5 not run | `09-VERIFICATION.md` G2 |
| 6 | `XPAY_DOCS_BASE_URL` not set in `deploy/staging.env` until a home site is deployed for staging | `11-VERIFICATION.md` G2 |
| 7 | Owner decisions D01–D08 remain open — they gate **Sandbox/Production** readiness, explicitly out of v1.1 scope | `DECISIONS-REQUIRED.md` |
| 8 | Evidence-format debt: many checklist rows lack inline exit codes; no raw logs for the Phase 8 round | audit tech-debt notes |

**Archived:** [`milestones/v1.1-REQUIREMENTS.md`](milestones/v1.1-REQUIREMENTS.md),
[`milestones/v1.1-ROADMAP.md`](milestones/v1.1-ROADMAP.md),
[`milestones/v1.1-SUMMARY.md`](milestones/v1.1-SUMMARY.md),
[`milestones/v1.1-AUDIT.md`](milestones/v1.1-AUDIT.md)
**Retrospective:** [`RETROSPECTIVE.md`](RETROSPECTIVE.md)
**Tag:** `v1.1` (local; push is an owner action)
