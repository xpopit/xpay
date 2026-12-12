# Phase 10: Thai Usage Docs — Verification Report

**Phase Goal:** เขียนคู่มือใช้งานภาษาไทยรายพื้นที่ (DOC-01), ลงทะเบียนครบทุกฉบับในสารบัญ /docs (DOC-02), และแก้คอลัมน์คู่มือของ UAT-CHECKLIST ทุกแถวให้ชี้กลับไปที่ section ของคู่มือไทยของตัวเอง (DOC-03) — ROADMAP Track C Phase 10 (เกณฑ์ 3 ข้อ) และเป็น dependency ของ Phase 11

**Verified:** 2026-12-12 (branch `checkpoint/baseline-gitmodules-ci`)
**Status:** **passed** — เกณฑ์ 3 ข้อมีหลักฐานรันจริงครบ (คำสั่ง + exit จริงด้านล่าง)

## GSD entry

- Skill `gsd-plan-phase` เรียกได้ (โหลด objective/process ครบ) แต่ orchestrator ต้องใช้ AskUserQuestion + spawn gsd-planner/gsd-plan-checker ซึ่ง subagent รันแบบ interactive ไม่ได้ → ทำ filesystem-fallback plan เองที่ `.planning/phases/10-thai-usage-docs/10-PLAN.md` (บันทึกไว้ในส่วน `<interfaces>` ของ plan — ตรงรูปแบบที่ Phase 8/9 ใช้)
- ไม่ได้แตะ `.planning/STATE.md` / `.planning/ROADMAP.md` (ตรวจด้วย `git status --porcelain` — ไม่มีไฟล์เหล่านี้ในรายการที่แก้ของ phase)

## Success Criteria (ROADMAP Track C, Phase 10)

| # | เกณฑ์ | ผล | หลักฐาน |
|---|---|---|---|
| 1 | Thai summary รายพื้นที่ (ขั้นตอน + ผลที่คาด + troubleshooting) | **PASS** | สร้าง `docs/th-*.md` **11 ไฟล์** ครอบคลุม checklist sections 1-11 (th-setup §1, th-api §2, th-console §3, th-checkout §4, th-simulator §5, th-webhooks §6, th-refunds §7, th-apps §8, th-providers §9, th-settings §10, th-modules §11.1-11.10) — ทุกไฟล์ขึ้นต้นด้วย H1 เดียว มีหัวข้อ ขั้นตอน/ผลที่คาด/แก้ปัญหา และผ่าน `go test ./docs/ -count=1` + `bun scripts/check-docs.ts` |
| 2 | `/docs` index ลิงก์ครบทุกฉบับ | **PASS** | ลงทะเบียนใน `cmd/xpay-home/docs-catalog.json` **11 entries** (section "คู่มือภาษาไทย") + รายการครบ 11 ลิงก์ใน `docs/README.md` ซึ่งเป็นหน้า landing ของ `/docs` (catalog slug "") — `bun scripts/check-docs.ts` → `Checked 33 public guides` (22 เดิม + 11 ใหม่) exit 0 |
| 3 | UAT checklist ทุกแถวลิงก์กลับไปที่ doc section ของตัวเอง | **PASS** | แทนคอลัมน์คู่มือครบ **84 แถว** (แถวตัวอย่าง 1 + §1-10 จำนวน 45 + §11.1-11.10 จำนวน 37 + §12 จำนวน 1) — สคริปต์ assert `replaced 84` และ `go test ./docs/ -count=1` (docs_links_test ตรวจ anchor ทุก link) exit 0 |

**Score:** 3/3 success criteria verified · **3/3 requirement IDs closed**

## Requirement IDs (REQUIREMENTS.md ↔ plans)

| Requirement | นิยาม | Source | Status | Evidence |
|---|---|---|---|---|
| DOC-01 | Thai usage summaries ใน `docs/` รายพื้นที่ quickstart-style (steps + expected + troubleshooting) | 10-PLAN Task 1 | ✓ CLOSED | 11 ไฟล์ `docs/th-*.md`; ตรวจเนื้อหา: ทุกไฟล์มีหัวข้อ "แก้ปัญหา" (troubleshooting) + ตาราง expected ในเนื้อหา — อ้างอิงพฤติกรรมจริงจาก `docs/*.md` ภาษาอังกฤษ + ผลรัน Phase 8-9 ใน UAT-CHECKLIST (ไม่แต่งพฤติกรรมเอง); gate ทั้งสอง exit 0 |
| DOC-02 | Docs index ลิงก์ครบทุกฉบับ (discoverable จาก `/docs`) | 10-PLAN Task 2 | ✓ CLOSED | `grep -c '"slug": "th-' cmd/xpay-home/docs-catalog.json` → **11**; `grep -c '](th-' docs/README.md` → **11**; `bun scripts/check-docs.ts` → `Checked 33 public guides` exit 0 |
| DOC-03 | ทุกแถวของ UAT checklist ลิงก์กลับไปที่ usage doc section ของตัวเอง | 10-PLAN Task 3 | ✓ CLOSED | สคริปต์แทน 84 แถว (`OK: replaced 84 guide links`) + ตรวจ `grep -n '](.*\.md#' docs/UAT-CHECKLIST.md \| grep -v 'th-\|UAT-GUIDE'` → **ว่างเปล่า** (ไม่เหลือลิงก์คู่มือชี้เอกสารอังกฤษโดยตรง); `go test ./docs/ -count=1` ตรวจ anchor ทุกอัน exit 0 |

## คำสั่งและ exit จริง (รัน 2026-12-12)

| คำสั่ง | exit | output จริง (สรุป) |
|---|---|---|
| `go test ./docs/ -count=1` | **0** | `ok github.com/xpopit/xpay/docs 0.518s` (ก่อนแก้ 1 anchor: `FAIL … links to th-checkout.md#เปิด-checkouturl, but … has no such heading` → แก้เป็น `#เปิด-checkout_url` ตาม githubSlug จริงของ Go ที่เก็บ `_` แล้วรันซ้ำผ่าน) |
| `bun scripts/check-docs.ts` | **0** | `Checked 33 public guides: unique routes, titles, local links, and heading anchors.` |
| `bun run --cwd frontend test:docs` (vitest รวม catalog.spec + docs.spec) | **0** | `Test Files 44 passed (44)` / `Tests 438 passed (438)` — รอบแรก fail 1: `ends the reading sequence without inventing another guide` (test ตรึง `/docs/testing` ต้องเป็น entry สุดท้าย) → แก้โดยย้ายบล็อก 11 entries ไปก่อน `testing` ใน `docs-catalog.json` (ไม่แก้ test) แล้วรันซ้ำผ่าน |
| `bun run --cwd frontend typecheck` | **0** | `tsc --noEmit && tsc --noEmit -p tsconfig.test.json` ผ่าน |
| `grep -nE 'pmx_[a-z0-9]{8,}\|whsec_[A-Za-z0-9+/=]{8,}\|postgres://…\|setup_code[=: ]+…' docs/th-*.md cmd/xpay-home/docs-catalog.json .planning/phases/10-thai-usage-docs/*.md` | **1** (ไม่พบ) | ไม่มี secret ในไฟล์ที่เขียนใหม่/แก้ของ phase |
| `grep -c 'คู่มือไทย §' docs/UAT-CHECKLIST.md` | — | `83` + แถว §12 ชี้ `UAT-GUIDE §สำหรับผู้ทดสอบ` 1 แถว = **84 แถวครบ** |

## กลไกฝัง/เส้นทางเข้า `/docs` (ตรวจแล้ว)

- `docs/embed.go:9,15` ฝังเฉพาะ `openapi.yaml` และ `i18n/` — **ไม่มี markdown ใน go:embed ใด ๆ ใน repo** (`grep -rn "go:embed" --include="*.go"` มีแค่ openapi/i18n/docs-catalog.json) → **ไม่ต้องแก้รายการ embed** คู่มือไทยเข้า `/docs` ผ่าน `import.meta.glob("../../../docs/*.md")` ที่ `frontend/home/src/docs.tsx:24-30` + ทะเบียนใน `cmd/xpay-home/docs-catalog.json` (ฝังโดย `//go:embed docs-catalog.json` ที่ `cmd/xpay-home/main.go:21`)
- anchor สองระบบต่างกันสำหรับหัวข้อไทย: checklist ใช้ `githubSlug` ของ `docs/docs_links_test.go` (เก็บ marks) ส่วนหน้าเว็บใช้ `headingSlug` ของ `frontend/home/src/docs/catalog.ts` (ตัด marks) — คู่มือไทยจึงลิงก์ข้ามไฟล์แบบไม่ใส่ anchor และ checklist ชี้ heading ไทยด้วย slug ที่ `docs_links_test` ตรวจผ่าน; raw HTML `<a id>` ถูก react-markdown escape (ตรวจจริงด้วย renderToStaticMarkup) จึงไม่ใช้ html anchor ในคู่มือที่ขึ้นเว็บ

## หมายเหตุ/ช่องว่าง (ตรง ๆ ไม่ปั้น)

- **ไม่ได้รัน** `bun run --cwd frontend test:home` (playwright e2e ต้อง build/เสิร์ฟเว็บไซต์) — ไม่ใช่คำสั่งที่ ask กำหนด; หน้าที่ชื่อ `docs.spec.ts` (playwright) จึงยังไม่ยืนยันในรอบนี้ ส่วน vitest `docs.spec.tsx` รันแล้วผ่าน
- แถวพื้นที่ 12 (UAT-06) ชี้ไป `UAT-GUIDE.md#user-demo` — UAT-GUIDE คือคู่มือไทยที่ REQ UAT-06 กำหนดให้ merchant ใช้คนเดียว จึงเป็น usage doc ที่ "ตรง" กับแถวนั้น (ไม่ใช่ th-*.md)
- `docs/UAT-GUIDE.{md,html,pdf}` ยังเป็น untracked ของเจ้าของ (มีมาก่อน phase นี้ ตาม gitStatus ตั้งต้น) — ไม่ได้แตะ
- `paymux-thai` แสดง `-dirty` (ไฟล์ `paymux-thai/pkg/hub/looseperms_test.go` mtime 2026-12-08) และ `pkg/hub/looseperms_test.go` (mtime 2026-12-12 12:38 ก่อนงาน phase เริ่ม 17:08) เป็นสภาพค้างของเจ้าของ — **ไม่ได้แก้** ไฟล์ต้องห้ามใด ๆ ใน phase นี้
- Phase 11 (HELP-01..03) จะนำ `docs/th-*.md` ไปเป็นปลายทางลิงก์ฝั่ง UI — anchor บนหน้าเว็บใช้ `headingSlug` (ตัด marks) หรือลิงก์ระดับเอกสาร `/docs/th-*` ก็ได้

## ไฟล์ที่เขียน/แก้ใน phase นี้

- ใหม่ 11 ไฟล์: `docs/th-setup.md`, `docs/th-api.md`, `docs/th-console.md`, `docs/th-checkout.md`, `docs/th-simulator.md`, `docs/th-webhooks.md`, `docs/th-refunds.md`, `docs/th-apps.md`, `docs/th-providers.md`, `docs/th-settings.md`, `docs/th-modules.md`
- แก้: `cmd/xpay-home/docs-catalog.json` (11 entries), `docs/README.md` (section คู่มือภาษาไทย), `docs/UAT-CHECKLIST.md` (คอลัมน์คู่มือ 84 แถว + บรรทัดอธิบาย)
- plan/verification: `.planning/phases/10-thai-usage-docs/10-PLAN.md`, `.planning/phases/10-thai-usage-docs/10-VERIFICATION.md`
