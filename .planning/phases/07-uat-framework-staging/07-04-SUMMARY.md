---
phase: 07-uat-framework-staging
plan: 04
subsystem: docs
tags: [uat, checklist, documentation, links, thai, staging]

# Dependency graph
requires:
  - phase: 07-03
    provides: "docs/UAT-CHECKLIST.md header + guard block + areas 1-6"
  - phase: 07-02
    provides: "docs/UAT-GATE-RUNS.md (link target must exist before linking)"
provides:
  - "UAT checklist inventory complete — areas 1-10 with real tables + section 11 Phase 9 pointer rows (UAT-01)"
  - "Working markdown link from the checklist to UAT-GATE-RUNS.md (gate run evidence)"
affects: [08-core-money-path-uat, 09-extended-modules-uat, 10-thai-usage-docs, 11-ui-help]

# Tech tracking
tech-stack:
  added: []
  patterns: ["checklist table: | ขั้น | รายการ | ผลที่ควรเห็น | หลักฐาน/สถานะ | คู่มือ |", "evidence column default ยังไม่รัน (Phase 8|9) — no PASS before real runs"]

key-files:
  created: []
  modified:
    - docs/UAT-CHECKLIST.md

key-decisions:
  - "Areas 7-10 rows fixed at 5 rows each (not ~4) per plan, evidence = ยังไม่รัน (Phase 8)"
  - "Section 11 pointer rows use คอลัมน์รายการ prefixed ดำเนินการใน Phase 9: with evidence ยังไม่รัน (Phase 9)"
  - "disputes and audit-log pointer rows link files only (no dedicated heading exists in billing.md / access-control.md) — allowed by plan and passes the link test"
  - "Header bullet about UAT-GATE-RUNS.md was rewired from plain text to a real markdown link (see Deviations)"

patterns-established:
  - "Per-area anchor + ## N. Heading + 5-column table, appended only — areas 1-6 never edited"

requirements-completed: [UAT-01]

# Metrics
duration: 2min
completed: 2026-12-12
---

# Phase 07 Plan 04: UAT checklist inventory complete — areas 7-10 + Phase 9 pointer rows

**Full UAT-01 inventory: `docs/UAT-CHECKLIST.md` now has 11 sections — 10 real checkable areas (setup → settings) plus 9 Phase 9 pointer rows — every row with steps / expected result / evidence-status / linked usage doc, all still `ยังไม่รัน`, link test green.**

## Performance

- **Duration:** 2 min
- **Started:** 2026-12-12T05:14:23Z
- **Completed:** 2026-12-12T05:16:34Z
- **Tasks:** 2/2
- **Files modified:** 1

## Accomplishments
- Added areas **7. Refunds**, **8. Apps / API keys**, **9. Providers / routing**, **10. Settings** — 5 rows each (20 rows), evidence `ยังไม่รัน (Phase 8)`, refund rows include a partial-refund check, refunds/providers rows state test mode/simulator only (T-7-02)
- Added **section 11 pointer rows** for the 9 Phase 9 areas (SDK/examples, connectors, subscriptions, disputes, invoices/credit notes, payouts, OIDC, MCP, audit log), each prefixed `ดำเนินการใน Phase 9:` with evidence `ยังไม่รัน (Phase 9)`
- Wired the `UAT-GATE-RUNS.md` markdown link (both header bullet and the section 11 reference line) now that plan 07-02 guarantees the file exists
- Cumulative `ยังไม่รัน (Phase 8|9)` rows = **56** (plan threshold ≥ 49); 11 numbered sections; zero `| PASS |` rows; zero external links; zero secrets

## Task Commits

Each task was committed atomically (staged only `docs/UAT-CHECKLIST.md`):

1. **Task 1: เพิ่มพื้นที่ 7-10 — refunds, apps/keys, providers/routing, settings** - `5dbee6d8` (docs)
2. **Task 2: เพิ่ม section 11 pointer rows (Phase 9) + ตรวจครบถ้วนรอบสุดท้าย** - `c8209e5a` (docs)

**Plan metadata:** (this SUMMARY commit — orchestrator/executor final docs commit)

## Files Created/Modified
- `docs/UAT-CHECKLIST.md` - appended areas 7-10 + section 11 pointer table + gate-runs link; areas 1-6 untouched

## Evidence — acceptance criteria (executed 2026-12-12, repo root)

### Task 1

| Command | Result | Verdict |
| --- | --- | --- |
| `grep -Fc '## 7. Refunds' docs/UAT-CHECKLIST.md` | 1 | PASS |
| `grep -Fc '## 8. Apps / API keys' docs/UAT-CHECKLIST.md` | 1 | PASS |
| `grep -Fc '## 9. Providers / routing' docs/UAT-CHECKLIST.md` | 1 | PASS |
| `grep -Fc '## 10. Settings' docs/UAT-CHECKLIST.md` | 1 | PASS |
| `grep -Fc '<a id="uat-refunds"></a>' …` (and uat-apps-keys, uat-providers-routing, uat-settings) | 1 each | PASS |
| `grep -Fc 'ยังไม่รัน (Phase 8)' docs/UAT-CHECKLIST.md` | 47 (≥ 40) | PASS |
| `grep -Fc 'partial' docs/UAT-CHECKLIST.md` | 1 (≥ 1) | PASS |
| `grep -Fc 'ไม่แตะระบบชำระเงินจริง' docs/UAT-CHECKLIST.md` | 1 (≥ 1) — guard intact (T-7-02) | PASS |
| `grep -Fc '](http' docs/UAT-CHECKLIST.md` | 0 | PASS |
| `grep -Fc '| ขั้น | รายการ | ผลที่ควรเห็น | หลักฐาน/สถานะ | คู่มือ |' docs/UAT-CHECKLIST.md` | 11 (≥ 11) | PASS |
| `go test ./docs/ -count=1` | `Go test: 12 passed in 1 packages`, exit 0 | PASS |

### Task 2

| Command | Result | Verdict |
| --- | --- | --- |
| `grep -Fc '## 11. Pointer rows' docs/UAT-CHECKLIST.md` | 1 | PASS |
| `grep -Fc '<a id="uat-phase9-pointers"></a>' docs/UAT-CHECKLIST.md` | 1 | PASS |
| `grep -Fc '](UAT-GATE-RUNS.md)' docs/UAT-CHECKLIST.md` | 2 (≥ 1) | PASS |
| `grep -Fc 'ดำเนินการใน Phase 9:' docs/UAT-CHECKLIST.md` | 9 (≥ 9) | PASS |
| `grep -Fc 'ยังไม่รัน (Phase 9)' docs/UAT-CHECKLIST.md` | 9 (≥ 9) | PASS |
| `grep -Ec 'ยังไม่รัน \(Phase 8\)\|ยังไม่รัน \(Phase 9\)' docs/UAT-CHECKLIST.md` | 56 (≥ 49) | PASS |
| `grep -Ec '\| PASS \|' docs/UAT-CHECKLIST.md` | 0 | PASS |
| `grep -Fc '](http' docs/UAT-CHECKLIST.md` | 0 | PASS |
| coverage greps `## 1.` … `## 10. Settings` (10 commands) | 1 each | PASS |
| `go test ./docs/ -count=1` | `ok github.com/xpopit/xpay/docs 0.213s`, exit 0 | PASS |

### Plan-level verification

| Command | Result | Verdict |
| --- | --- | --- |
| `go test ./docs/ -count=1` | exit 0 (`Go test: 12 passed in 1 packages` / `ok … 0.213s`) | PASS |
| `grep -c '^## [0-9]\+\. ' docs/UAT-CHECKLIST.md` | 11 | PASS |
| `grep -Ec '\| PASS \|' docs/UAT-CHECKLIST.md` | 0 | PASS |
| `grep -Fc '](http' docs/UAT-CHECKLIST.md` | 0 | PASS |
| `grep -Ec 'pmx_(test\|live)_(sk\|pk)_[A-Za-z0-9]{8}\|whsec_[A-Za-z0-9]{8}' docs/UAT-CHECKLIST.md` | 0 | PASS |

## Decisions Made
- Pointer rows for disputes/audit log link files without anchors (`billing.md`, `access-control.md`) because neither doc has a dedicated heading — explicitly allowed by the plan and verified by the link test
- `connectors` pointer row links the real heading `connectors.md#1-the-shape-of-a-connector` (slug verified by `go test ./docs/`)

## Deviations from Plan

### Auto-fixed Issues

**1. [Rule 1 - Doc accuracy] Header bullet still claimed UAT-GATE-RUNS.md was not yet linked**
- **Found during:** Task 2 (section 11 wiring)
- **Issue:** Plan 07-03 wrote the header bullet as plain text "ยังไม่ลิงก์จากเอกสารนี้ — จะเพิ่มลิงก์ใน plan 07-04"; after this plan added the link, that statement would be false
- **Fix:** Rewrote the bullet to `- ผลรัน gate อัตโนมัติ: [UAT-GATE-RUNS.md](UAT-GATE-RUNS.md) (คำสั่งจริง + exit จริง + สรุป output จริง)`
- **Files modified:** docs/UAT-CHECKLIST.md (header bullet only — areas 1-6 untouched)
- **Verification:** `grep -Fc '](UAT-GATE-RUNS.md)'` = 2; `go test ./docs/ -count=1` exit 0
- **Committed in:** c8209e5a (part of Task 2 commit)

---
**Total deviations:** 1 auto-fixed (1 doc accuracy)
**Impact on plan:** No scope creep — one stale header sentence corrected; all plan acceptance criteria met as written.

## Threat model coverage
- **T-7-02** (guard + test mode wording): `ไม่แตะระบบชำระเงินจริง` = 1 (guard intact); refunds rows 1 and 3 and providers rows 1, 3, 5 name test mode/simulator — PASS
- **T-7-01** (no real keys/external links): secret-pattern grep = 0, `](http` = 0 — PASS
- **T-7-03** (no premature PASS): `| PASS |` = 0, cumulative ยังไม่รัน = 56 — PASS
- **T-7-05 / T-7-08** (link graph / relative links only): `go test ./docs/ -count=1` exit 0 — PASS
- No new threat surface introduced (documentation only; no endpoints/auth/schema changes)

## Known Stubs
None — no placeholder/empty-value stubs; `ยัง未...` statuses are intentional (rows awaiting Phase 8/9 execution), not stubs.

## Issues Encountered
None — both tasks passed acceptance on first run.

## User Setup Required
None - no external service configuration required.

## Next Phase Readiness
- Phase 8 can consume areas 1-10 of `docs/UAT-CHECKLIST.md` immediately; Phase 9 knows its scope from the 9 pointer rows in section 11
- Per objective: **STATE.md, ROADMAP.md and REQUIREMENTS.md were NOT modified** — orchestrator owns those writes (UAT-01 checkbox + roadmap progress)
- Note for whoever runs Phase 8: gate-run evidence lives in `docs/UAT-GATE-RUNS.md` (2 FAIL rows there — govulncheck on go1.27.4 — are pre-existing and out of this plan's scope)

---
*Phase: 07-uat-framework-staging · plan 04*
*Completed: 2026-12-12*

## Self-Check: PASSED

- Files: `docs/UAT-CHECKLIST.md` FOUND, `.planning/phases/07-uat-framework-staging/07-04-SUMMARY.md` FOUND
- Commits: `5dbee6d8` FOUND, `c8209e5a` FOUND (via `git log --oneline --all`); no `Co-authored-by`/`Generated-by`/`Signed-off-by` trailers in any plan-07-04 commit (auto-added trailers were stripped by message rewrite)
- All Task 1 + Task 2 acceptance criteria re-run after SUMMARY creation: PASS (cumulative ยังไม่รัน = 56, sections = 11, `| PASS |` = 0, `](http` = 0, secrets = 0, guard = 1)
- `go test ./docs/ -count=1` → exit 0 (`ok github.com/xpopit/xpay/docs 0.355s`)
- Owner-dirty files untouched: `pkg/hub/looseperms_test.go`, `paymux-thai`, `xpay-platform/` not staged
