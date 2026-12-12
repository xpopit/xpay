---
phase: 07-uat-framework-staging
plan: 03
subsystem: docs
tags: [uat, checklist, docs, thai, evidence, webhooks, api, dashboard]

# Dependency graph
requires:
  - phase: 07-01
    provides: docs/UAT-ENV.md (staging URL + local demo standard the checklist header links)
provides:
  - docs/UAT-CHECKLIST.md — UAT checklist inventory (header + guard + evidence rules + areas 1-6: setup/first-run, API /v1, operator console, pay page, checkout simulator, webhooks out+in)
affects: [07-uattest-plan-04, 08, 09, 10, 11]

# Tech tracking
tech-stack:
  added: []
  patterns:
    - "checklist table schema: | ขั้น | รายการ | ผลที่ควรเห็น | หลักฐาน/สถานะ | คู่มือ | with default evidence ยังไม่รัน (Phase 8)"
    - "explicit <a id=\"uat-*\"> anchors for Thai headings (docs link test)"

key-files:
  created:
    - docs/UAT-CHECKLIST.md
  modified: []

key-decisions:
  - "UAT-GATE-RUNS.md mentioned as plain text only in the header (no markdown link) — link belongs to plan 07-04 per 07-02 parallel-run ordering"
  - "Template/example row in 'วิธีใช้ตาราง' is labeled ตัวอย่าง (ไม่ใช่แถวตรวจสอบ) so it is never mistaken for a real checklist row"

patterns-established:
  - "UAT checklist row: Thai copy-paste step + observable expected result + ยังไม่รัน (Phase 8) evidence cell + relative usage-doc link"

requirements-completed: []

# Metrics
duration: 3min
completed: 2026-12-12
---

# Phase 7 Plan 03: UAT checklist inventory (header + guard + areas 1-6) Summary

**docs/UAT-CHECKLIST.md backbone created: Thai 5-column UAT inventory with guard block, evidence rules, and six verified areas (setup, API /v1, console, pay page, simulator, webhooks) — every row ยังไม่รัน (Phase 8), all links pass `go test ./docs/`**

## Performance

- **Duration:** ~3 min
- **Started:** 2026-12-12T05:07:55Z
- **Completed:** 2026-12-12T05:10:02Z
- **Tasks:** 2/2
- **Files modified:** 1

## Accomplishments
- Header + guard block (`ไม่แตะระบบชำระเงินจริง`, `ห้ามแก้ไขแต่งตัวเลข หรือปั้นผลเทส`) + honest-gap rule + 4-item evidence rules (UAT-GUIDE §8.2) locked at top of the checklist
- Areas 1-6 filled with copy-paste Thai steps, observable expected results, `ยังไม่รัน (Phase 8)` in every evidence cell (27 occurrences), and relative links to real usage-doc headings
- `UAT-ENV.md` linked from the header; `UAT-GATE-RUNS.md` referenced as plain text only (no `](...)` — anti-regression grep count 0)
- Zero external `](http` links, zero secrets, all anchors confirmed by the docs link test

## Evidence (commands + exit codes)

| # | Check | Command | Result | Exit |
|---|---|---|---|---|
| 1 | file exists | `test -f docs/UAT-CHECKLIST.md` | yes | 0 |
| 2 | table headers (Task 1 ≥4 → Task 2 ≥7) | `grep -Fc '\| ขั้น \| รายการ \| ผลที่ควรเห็น \| หลักฐาน/สถานะ \| คู่มือ \|' docs/UAT-CHECKLIST.md` | 7 | 0 |
| 3 | guard: no real payment systems | `grep -Fc 'ไม่แตะระบบชำระเงินจริง' docs/UAT-CHECKLIST.md` | 1 | 0 |
| 4 | guard: no fabricated results | `grep -Fc 'ห้ามแก้ไขแต่งตัวเลข หรือปั้นผลเทส' docs/UAT-CHECKLIST.md` | 1 | 0 |
| 5 | headings 1-3 / 4-6 each ==1 | `grep -Fc '## N. ...'` per heading | 1 each (6 checks) | 0 |
| 6 | anchors uat-setup/api-v1/console/paypage/simulator/webhooks | `grep -Fc '<a id="uat-*"></a>'` | 1 each (6 checks) | 0 |
| 7 | UAT-ENV link present | `grep -Fc 'UAT-ENV.md' docs/UAT-CHECKLIST.md` | 1 | 0 |
| 8 | evidence default rows | `grep -Fc 'ยังไม่รัน (Phase 8)' docs/UAT-CHECKLIST.md` | 27 (Task 1: 15 ≥12; Task 2: 27 ≥24) | 0 |
| 9 | no external links | `grep -Fc '](http' docs/UAT-CHECKLIST.md` | 0 | 1 (no match — expected) |
| 10 | no UAT-GATE-RUNS link | `grep -Fc '](UAT-GATE-RUNS.md' docs/UAT-CHECKLIST.md` | 0 | 1 (no match — expected) |
| 11 | no secrets (T-7-01) | `grep -Ec 'pmx_(test\|live)_(sk\|pk)_[A-Za-z0-9]{8}\|whsec_[A-Za-z0-9]{8}' docs/UAT-CHECKLIST.md` | 0 | 1 (no match — expected) |
| 12 | link/anchor test | `go test ./docs/ -count=1` | `ok github.com/xpopit/xpay/docs` (both tasks, re-run after Task 2 fix) | 0 |

## Task Commits

Each task was committed atomically:

1. **Task 1: สร้าง docs/UAT-CHECKLIST.md — หัวเอกสาร + กฎ + พื้นที่ 1-3** - `39f6ad0` (docs)
2. **Task 2: เพิ่มพื้นที่ 4-6 — pay page, checkout simulator, webhooks** - `4dc73ea` (docs)

**Plan metadata:** SUMMARY committed separately as `docs(07-03)` (see final commit)

## Files Created/Modified
- `docs/UAT-CHECKLIST.md` (created, 102 lines) — UAT checklist inventory: header/env pointer, guard block, usage-table template + evidence rules, areas 1-6 with 5-column tables

## Decisions Made
- Header mentions `UAT-GATE-RUNS.md` as **plain text only** (no markdown link) because plan 07-02 produced that file in parallel and the docs link test would fail on a link written before the file existed; plan 07-04 adds the real link (per 07-03 plan rule).
- Template row in the "วิธีใช้ตาราง" section is explicitly labeled `ตัวอย่าง (ไม่ใช่แถวตรวจสอบ)` so it cannot be mistaken for an unexecuted checklist row.

## Deviations from Plan

### Auto-fixed Issues

**1. [Rule 1 - Bug] Fixed broken anchor slug `quickstart.md#7-make-a-payment`**
- **Found during:** Task 2 (เพิ่มพื้นที่ 4-6) — first `go test ./docs/` run
- **Issue:** Link test failed: heading `## 7. Make a payment (1 minute)` slugs to `7-make-a-payment-1-minute`, not `7-make-a-payment`
- **Fix:** Corrected the link target in the simulator Succeed row to `quickstart.md#7-make-a-payment-1-minute` (source heading untouched, per plan rule)
- **Files modified:** docs/UAT-CHECKLIST.md
- **Verification:** `go test ./docs/ -count=1` → exit 0 after fix
- **Committed in:** `4dc73ea` (part of Task 2 commit)

---
**Total deviations:** 1 auto-fixed (1 bug)
**Impact on plan:** Purely a link-target correction inside the new file; no scope creep, source headings unchanged.

## Issues Encountered
- None beyond the anchor slug fix above (caught by the mandated link test before commit, as designed by T-7-05).

## User Setup Required
None - no external service configuration required.

## Known Stubs
None — all `ยังไม่รัน (Phase 8)` cells are the plan's intentional default state (T-7-03), to be filled only by real Phase 8 runs.

## Threat Flags
None — no new security surface beyond the plan's `<threat_model>` (all mitigations applied: guard greps pass, no external links, no secrets, link test green).

## Next Phase Readiness
- Plan 07-04 (depends on 07-02) can now add the real `UAT-GATE-RUNS.md` link and the remaining areas 7-11.
- Phases 8-9 have a stable backbone: areas 1-6 with per-row evidence cells awaiting real runs.
- UAT-01 remains **partial** (half delivered); requirement not marked complete — plan 07-04 closes it.

---
*Phase: 07-uat-framework-staging*
*Completed: 2026-12-12*

## Self-Check: PASSED
- FOUND: .planning/phases/07-uat-framework-staging/07-03-SUMMARY.md
- FOUND: commit 39f6ad0 (Task 1)
- FOUND: commit 4dc73ea (Task 2)
- docs/UAT-CHECKLIST.md = 102 lines (matches claim above)
