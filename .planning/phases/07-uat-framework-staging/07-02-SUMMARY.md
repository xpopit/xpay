---
phase: 07-uat-framework-staging
plan: 02
subsystem: testing
tags: [uat, gates, evidence, smoke, ci, staging, env-02]

# Dependency graph
requires:
  - phase: 07-01
    provides: staging URL มาตรฐาน docs/UAT-ENV.md (healthz/readyz ที่ 127.0.0.1:18081)
provides:
  - docs/UAT-GATE-RUNS.md — ตาราง verdict gate พร้อมคำสั่งจริง + exit จริง + สรุป output จริง (ENV-02 evidence)
affects: [08-uat-flows, 09-uat-flows, 10-thai-summaries, 11-ui-help]

# Tech tracking
tech-stack:
  added: []
  patterns: [evidence-row-schema (closure-matrix style under docs/), redaction-sed-before-paste]

key-files:
  created: [docs/UAT-GATE-RUNS.md]
  modified: []

key-decisions:
  - "คอลัมน์/สไตล์ตาราง copy มาจาก .re/round2/closure-matrix.md แต่เก็บไว้ใต้ docs/ ให้ version กับโค้ด (plan กำหนด)"
  - "แถว sub-check ของ ci.sh checks (4a/4b) ใช้ exit ที่ได้จาก log + set -euo pipefail — บันทึกเป็น DERIVED-FROM-LOG ใน evidence file ไม่แกล้งทำเป็นการรันแยก"
  - "e2e-full ทำเครื่อง NOT_APPLICABLE ตามขอบเขตรอบ v1 ที่ owner เลือก (smoke/CI subset)"

patterns-established:
  - "Evidence row: | ID | gate | คำสั่ง | exit | ผล/สรุป | สถานะ | เหตุผล | — PASS ทุกแถวต้องคู่กับ exit=0"

requirements-completed: [ENV-02]

# Metrics
duration: 15min
completed: 2026-12-12
---

# Phase 7 Plan 02: UAT gate runs evidence summary

**บันทึกการรัน gate จริง (staging health + G08 sqlite smoke + G02 ci checks) ลง `docs/UAT-GATE-RUNS.md` ครบ 8 แถว ทุกแถวมีคำสั่ง copy-paste ได้ + exit จริง + สรุป output จริง — smoke ผ่าน, ci checks ล้มที่ govulncheck ตรงตามหลักฐาน**

## Performance

- **Duration:** ~15 min
- **Started:** 2026-12-12T02:52:05Z
- **Completed:** 2026-12-12T03:07Z
- **Tasks:** 2/2
- **Files modified:** 1 (docs/UAT-GATE-RUNS.md)

## Accomplishments

- รัน gate subset ครบทุกคำสั่งในแผน (compose, healthz, readyz, smoke, ci checks) เก็บ command + exit + log ลง `/tmp/uat-p7-evidence.txt` (7 บรรทัด exit, 5 บรรทัด `== CMD:`) ไม่มี key จริงหลุด (grep 0 match)
- `docs/UAT-GATE-RUNS.md` มีตาราง 8 แถว (PASS 4 / FAIL 2 / BLOCKED 1 / NOT_APPLICABLE 1) ผ่าน acceptance ทุกข้อ + `go test ./docs/ -count=1` exit 0
- ผลจริง: healthz `{"status":"ok"}` exit 0 · readyz `{"status":"ready"}` exit 0 · smoke `smoke: all runs passed` exit 0 · `bash scripts/ci.sh checks` exit 1 (govulncheck `exit status 3`, 6 stdlib vulns ใน go1.27.4)

## Evidence table (รันจริง 2026-12-12)

| # | คำสั่ง | exit | สรุป output | สถานะ |
| --- | --- | --- | --- | --- |
| 1 | `docker compose --env-file deploy/staging.env -f deploy/docker-compose.staging.yml up -d` | 1 | `Cannot connect to the Docker daemon at tcp://10.252.1.2:2375` | BLOCKED |
| 2 | `curl -fsS http://127.0.0.1:18081/healthz` | 0 | `{"status":"ok"}` | PASS |
| 3 | `curl -fsS http://127.0.0.1:18081/readyz` | 0 | `{"status":"ready"}` | PASS |
| 4 | `env -u XPAY_TEST_POSTGRES_URL XPAY_SMOKE_SQLITE_ONLY=1 bash scripts/smoke.sh` | 0 | `SMOKE OK` + `smoke: all runs passed` | PASS |
| 5 | `bash scripts/ci.sh checks` | 1 | `Your code is affected by 6 vulnerabilities from the Go standard library` + `exit status 3` | FAIL |
| 6 | `bash scripts/e2e-full.sh` | ไม่ได้รัน | — | NOT_APPLICABLE |

acceptance greps ที่รันจริง: smoke command = 1, ci command = 4, healthz = 1, UAT-ENV.md = 1, status rows = 12, `ไม่มีหลักฐาน` = 1, secret pattern = 0, `awk` PASS-without-exit-0 = 0 → ทุกตัวผ่าน; `go test ./docs/ -count=1` → `ok github.com/xpopit/xpay/docs 0.205s` exit 0

## Task Commits

1. **Task 1: รัน gate subset เก็บหลักฐาน** — ไม่มีไฟล์ repo (หลักฐานอยู่ใน `/tmp/uat-p7-evidence.txt` + `/tmp/uat-p7-*.log` ชั่วคราว ตาม `<files>` ของแผน) → ไม่ต้อง commit
2. **Task 2: เขียน docs/UAT-GATE-RUNS.md** — `971807c1` (docs)

**Plan metadata:** commit `docs(07-02): add plan 07-02 execution summary` (ไฟล์นี้เอง)

## Files Created/Modified

- `docs/UAT-GATE-RUNS.md` - ตาราง verdict gate ของ ENV-02 (8 แถว) + legend 4 verdicts + บรรทัด redaction §8.1 + วิธีรันซ้ำ
- `/tmp/uat-p7-evidence.txt`, `/tmp/uat-p7-*.log` - หลักฐานดิบชั่วคราว (ลบได้ สรุปฝังในเอกสารแล้ว)

## Deviations from Plan

### Auto-fixed Issues

**1. [Rule 3 - Blocking] compose up ต่อกับ docker daemon ไม่ได้**
- **Found during:** Task 1 (ขั้นตอนที่ 1)
- **Issue:** `docker compose … up -d` exit 1 — `DOCKER_HOST=tcp://10.252.1.2:2375` เข้าไม่ถึง daemon (stack เดิมที่ 127.0.0.1:18081 ยังรันอยู่และผ่าน health ทั้งคู่)
- **Fix:** ไม่ retry, ไม่แก้ environment — บันทึกเป็นแถว `ENV-02-0` = BLOCKED พร้อมเหตุผลในเอกสาร (ตามข้อห้าม "ห้าม retry เกิน 1 ครั้ง")
- **Files modified:** docs/UAT-GATE-RUNS.md
- **Verification:** healthz/readyz รันแล้ว exit 0 ทั้งคู่ → target ใช้งานได้จริง
- **Committed in:** 971807c1 (Task 2)

**2. [Rule 1 - Evidence transparency] แถว sub-check ของ ci checks ต้องแยก exit ออกจาก log**
- **Found during:** Task 2 (ขั้นตอนที่ 4)
- **Issue:** แผนให้แตกแถว 4a/4b เมื่อมี sub-check ล้ม แต่ `scripts/ci.sh checks` รันรวมกันและไม่มีทางสั่ง sub-check แยก — แถว PASS ต้องมี `exit=0` คู่ใน evidence file
- **Fix:** บันทึก exit ของกลุ่มก่อน govulncheck (=0 จาก `set -euo pipefail` ที่ `scripts/ci.sh:28` + หัวข้อ `==>` ครบ 11 บรรทัด) และ exit ของ govulncheck (=3 จากข้อความ `exit status 3` ใน log) เป็นบรรทัด `DERIVED-FROM-LOG` ใน `/tmp/uat-p7-evidence.txt` พร้อมหมายเหตุวิธีสรุปใต้ตารางในเอกสาร — ไม่แกล้งทำเป็นการรันแยก
- **Files modified:** docs/UAT-GATE-RUNS.md, /tmp/uat-p7-evidence.txt
- **Verification:** `awk` PASS-without-exit-0 = 0
- **Committed in:** 971807c1

---

**Total deviations:** 2 (1 blocking environment, 1 evidence-derivation transparency note)
**Impact on plan:** ไม่มี scope creep — ไม่ได้แก้โค้ด/สคริปต์ใด ๆ เพื่อให้ gate ผ่าน ตามข้อห้ามของแผน

## Issues Encountered

- **govulncheck FAIL (exit 3):** 6 ช่องโหว่ standard library ใน go1.27.4 (fixed in go1.27.5) — บันทึกเป็น FAIL ตามจริง ไม่แก้ (นอกขอบเขต; ต้องอัปเดต toolchain)
- **FP-002 ไม่ซ้ำ:** qa-gates skill ระบุว่า host ไม่มี bun แต่รอบนี้ `bun install v1.4.3` รันได้จริงใน `s_react`/`s_js_sdk` → ไม่มี sub-check ไหน BLOCKED เพราะ bun (สังเกตไว้ ไม่แก้ skill ในแผนนี้)
- **docker daemon ที่ `DOCKER_HOST` ชี้เข้าไม่ถึง:** ต่างจาก blocker `up --build` ใน docs/UAT-ENV.md (อันนั้นคือ build context `docs/i18n`) — stack เดิมยังรันปกติ

## Known Stubs

None — ไม่มี hardcoded empty / placeholder / TODO ในไฟล์ที่สร้าง

## Threat Flags

None — เอกสารใหม่ไม่เพิ่ม endpoint/auth/schema surface; แถวกวดขันด้วย acceptance grep secret = 0 (T-7-06/T-7-01 mitigate ผ่าน)

## Next Phase Readiness

- ENV-02 ปิดแล้ว: เจ้าของมีตารางให้ copy-paste รันซ้ำได้ทุกแถว (รวมแถวที่ FAIL/BLOCKED พร้อมเหตุผล)
- ค้างสำหรับงานอื่น (ไม่ใช่แผนนี้): docker host ที่ `DOCKER_HOST` ชี้, govulncheck stdlib go1.27.4 → go1.27.5, `up --build` build context `docs/i18n`
- แผน 07-03/07-04 ใช้ `docs/UAT-ENV.md` + `docs/UAT-GATE-RUNS.md` เป็น evidence source ได้เลย

## Self-Check: PASSED

- FOUND: `docs/UAT-GATE-RUNS.md`
- FOUND: `.planning/phases/07-uat-framework-staging/07-02-SUMMARY.md`
- FOUND: commit `971807c1`
- ไม่มีการแก้ `.planning/STATE.md` / `.planning/ROADMAP.md` (`git status` แสดงเฉพาะไฟล์ owner-dirty เดิม `xpay-platform/.planning/STATE.md` ที่ไม่ได้แตะ)

---
*Phase: 07-uat-framework-staging*
*Completed: 2026-12-12*
