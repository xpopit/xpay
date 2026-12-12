---
phase: 10-thai-usage-docs
plan: 01
type: execute
wave: 1
depends_on:
  - 09-extended-modules-uat
files_modified:
  - docs/th-setup.md
  - docs/th-api.md
  - docs/th-console.md
  - docs/th-checkout.md
  - docs/th-simulator.md
  - docs/th-webhooks.md
  - docs/th-refunds.md
  - docs/th-apps.md
  - docs/th-providers.md
  - docs/th-settings.md
  - docs/th-modules.md
  - cmd/xpay-home/docs-catalog.json
  - docs/README.md
  - docs/UAT-CHECKLIST.md
  - .planning/phases/10-thai-usage-docs/10-VERIFICATION.md
autonomous: true
requirements:
  - DOC-01
  - DOC-02
  - DOC-03
must_haves:
  truths:
    - " คู่มือไทย quickstart-style (ขั้นตอน + ผลที่คาด + troubleshooting) ครบทุกพื้นที่ที่ checklist sections 1-11 อ้างถึง — เนื้อหาอิงพฤติกรรมจริงจาก docs/*.md ภาษาอังกฤษ + หลักฐานรันจริงใน UAT-CHECKLIST ห้ามแต่งพฤติกรรมเอง"
    - " ทุกฉบับลงทะเบียนใน cmd/xpay-home/docs-catalog.json (สารบัญ /docs) ครบ 11 ฉบับ + ลิงก์จาก docs/README.md หน้า /docs landing"
    - " คอลัมน์คู่มือของ docs/UAT-CHECKLIST.md ทุกแถวชี้กลับไปที่ section ของคู่มือไทยของตัวเอง (anchor = githubSlug ของหัวข้อไทย ตาม docs/docs_links_test.go)"
    - " ห้ามมี secret จริงในเอกสารใด ๆ (pmx_*, whsec_*, setup_code จริง, master key, postgres URL) — กล่าวถึงเฉพาะชื่อ field/หลักการ"
    - " ผ่าน gate ทั้งสองก่อน commit: go test ./docs/ -count=1 และ bun scripts/check-docs.ts (exit 0 ทั้งคู่)"
    - " ห้ามแตะไฟล์ต้องห้าม: pkg/hub/looseperms_test.go, paymux-thai/**, xpay-platform/**, .planning/STATE.md, .planning/ROADMAP.md"
  artifacts:
    - path: "docs/th-setup.md … docs/th-modules.md (11 ไฟล์)"
      provides: "DOC-01 — Thai usage summaries รายพื้นที่ checklist §1-11"
      contains: "ขั้นตอน + ผลที่คาด + แก้ปัญหา"
    - path: "cmd/xpay-home/docs-catalog.json"
      provides: "DOC-02 — สารบัญ /docs ครบทุกฉบับไทย"
      contains: "slug/title/section/description/source"
    - path: "docs/UAT-CHECKLIST.md"
      provides: "DOC-03 — checklist ↔ คู่มือไทย traceability ทุกแถว"
      contains: "คู่มือ"
  key_links:
    - from: "docs/UAT-CHECKLIST.md"
      to: "docs/th-*.md"
      via: "คอลัมน์คู่มือชี้ heading ของคู่มือไทย (githubSlug)"
      pattern: "th-[a-z]+\\.md#"
    - from: "docs/README.md"
      to: "docs/th-*.md"
      via: "รายการคู่มือภาษาไทยบนหน้า index /docs"
      pattern: "th-[a-z]+\\.md"
    - from: "docs/th-*.md"
      to: "docs/quickstart.md, api-guide.md, …"
      via: "เอกสารต้นฉบับอังกฤษที่สรุปมาจาก"
      pattern: "\\.md(#.*)?"
---
<objective>
เขียนคู่มือใช้งานภาษาไทย (Thai Usage Docs) ปิด Phase 10: DOC-01 คู่มือไทย
quickstart-style ครบทุกพื้นที่ของ checklist sections 1-11, DOC-02 ลงทะเบียนทุกฉบับ
ในสารบัญ /docs (cmd/xpay-home/docs-catalog.json + docs/README.md), DOC-03 แก้คอลัมน์
คู่มือของ docs/UAT-CHECKLIST.md ทุกแถวให้ชี้กลับไปที่ section ของคู่มือไทยของตัวเอง
Purpose: ตามเกณฑ์สำเร็จ 3 ข้อของ ROADMAP Phase 10 และเป็น dependency ของ Phase 11
Output: docs/th-*.md 11 ไฟล์ + catalog ที่อัปเดต + UAT-CHECKLIST ที่แก้แล้ว + 10-VERIFICATION.md
</objective>
<execution_context>
@$HOME/.claude/get-shit-done/workflows/plan-phase.md
</execution_context>
<context>
@.planning/ROADMAP.md
@.planning/REQUIREMENTS.md
@docs/UAT-CHECKLIST.md
@docs/docs_links_test.go
@docs/embed.go
@cmd/xpay-home/docs-catalog.json
@.planning/phases/09-extended-modules-uat/09-VERIFICATION.md
@AGENTS.md
<interfaces>
<!-- GSD entry — บันทึกสถานะการเรียก -->
Skill "gsd-plan-phase" เรียกได้ (โหลด objective/process ครบจาก skill content) แต่
orchestrator ของสกิลต้องใช้ AskUserQuestion + spawn gsd-planner/gsd-plan-checker
ซึ่ง subagent รันแบบ interactive ไม่ได้ → ทำ filesystem-fallback plan ไฟล์นี้เอง
จาก ROADMAP Track C Phase 10 (เกณฑ์ 3 ข้อ) + REQUIREMENTS DOC-01..03
(เหมือนที่ Phase 8/9 บันทึกไว้) — ห้ามแก้ .planning/STATE.md / .planning/ROADMAP.md
(เป็นหน้าที่ orchestrator)
<!-- กลไกที่สืบไว้ก่อนเริ่ม (read-only) -->
สารบัญ /docs = cmd/xpay-home/docs-catalog.json (frontend/home/src/docs/catalog.ts
import ด้วย `with { type: "json" }`); หน้า /docs landing = docs/README.md (slug "")
- กลไกตรวจลิงก์: docs/docs_links_test.go (mdLinkRE + githubSlug + htmlIDRE — ตรวจ
  README.md + docs/*.md ทุกไฟล์) และ scripts/check-docs.ts (ตรวจเฉพา catalog guides:
  title H1 หนึ่งเดียว, route ซ้ำ, local link, anchor = headingSlug ของ catalog.ts)
- slug สองตัวต่างกันสำหรับหัวข้อไทย: githubSlug (Go, เก็บ \p{M} marks) vs
  headingSlug (JS, ตัด marks) → anchor ที่ checklist ใช้ต้องเป็น githubSlug
  (checklist ไม่ได้อยู่ใน catalog จึงไม่ถูก check-docs ตรวจ) และคู่มือไทย
  ลิงก์ข้ามไฟล์แบบไม่ใส่ anchor เพื่อไม่ให้สอง test ขัดกัน
- react-markdown ไม่มี rehype-raw → raw HTML `<a id>` ถูก escape เป็นข้อความ
  ที่เห็นบนหน้าเว็บ จึงห้ามใช้ html anchor ในคู่มือที่ลงทะเบียนใน catalog
- docs/embed.go ฝังเฉพาะ openapi.yaml + i18n (ไม่ฝัง markdown) — คู่มือไทยเข้า
  /docs ผ่าน import.meta.glob("../../../docs/*.md") ใน frontend/home/src/docs.tsx
  จึงไม่ต้องแก้รายการ embed
<!-- ผล Phase 8-9 ที่เป็นต้นทางเนื้อหา -->
UAT-CHECKLIST sections 1-11 มีหลักฐานรันจริงครบ (08/09-VERIFICATION.md) —
เนื้อหาคู่มือไทยอิงพฤติกรรมจริงจาก docs/*.md ภาษาอังกฤษ + ผลรันเหล่านั้น
</interfaces>

<plan>
1. สร้าง docs/th-*.md 11 ไฟล์ (รายพื้นที่ตาม checklist §1-11):
   th-setup (§1), th-api (§2), th-console (§3 + บรรทัด login ของ §1), th-checkout (§4),
   th-simulator (§5), th-webhooks (§6), th-refunds (§7), th-apps (§8),
   th-providers (§9), th-settings (§10 + §3.4), th-modules (§11.1-11.10) —
   แต่ละไฟล์: H1 เดียวขึ้นต้น "# ", หัวข้อไทยตามรูปแบบ quickstart
   (ขั้นตอน + ผลที่คาด + แก้ปัญหา), ลิงก์ไปเอกสารอังกฤษต้นฉบับ
2. ลงทะเบียนทั้ง 11 ฉบับใน cmd/xpay-home/docs-catalog.json (section "คู่มือภาษาไทย")
   + เพิ่มรายการใน docs/README.md (DOC-02)
3. แทนคอลัมน์คู่มือใน docs/UAT-CHECKLIST.md ทุกแถว (แถวตัวอย่าง + §1-11 + §12)
   ด้วยลิงก์ไป th-*.md#<githubSlug ของหัวข้อไทย> — คำนวณ slug ด้วยสคริปต์ port
   ของ githubSlug (docs_links_test.go:24-39) ห้ามเดา slug
4. รัน gate: `go test ./docs/ -count=1` และ `bun scripts/check-docs.ts`
   (ทั้งคู่ exit 0) — ถ้า fail แก้เอกสาร/ลิงก์ ไม่แก้ test
5. เขียน 10-VERIFICATION.md (เกณฑ์ 3 ข้อ → ผลจริง, REQ-IDs, คำสั่ง + exit)
6. commit รายเส้นทางด้วย git identity ของ repo (ไม่มี Co-authored-by/Signed-off-by)
</plan>

<exit_criteria>
- DOC-01: docs/th-*.md 11 ไฟล์ครอบคลุม checklist §1-11 แต่ละพื้นที่มี
  ขั้นตอน + ผลที่คาด + troubleshooting; `go test ./docs/ -count=1` exit 0
- DOC-02: docs-catalog.json มีรายการครบทั้ง 11 slug + docs/README.md ลิงก์ครบ;
  `bun scripts/check-docs.ts` exit 0 (Checked 33 public guides …)
- DOC-03: ทุกแถวใน docs/UAT-CHECKLIST.md ชี้ไป th-*.md#… หรือ UAT-GUIDE.md#user-demo;
  ไม่เหลือลิงก์คู่มือคอลัมน์สุดท้ายชี้ไฟล์เอกสารอังกฤษโดยตรง (นอกเหนือจาก
  ลิงก์ภายใน cell อื่น ๆ ที่ไม่ใช่คอลัมน์คู่มือ)
- ไม่มี secret จริงในไฟล์ที่เขียนใหม่/แก้ (grep ตรวจ)
- ไฟล์ต้องห้าม 4 รายการไม่ถูกแตะ (git status ตรวจ)
</exit_criteria>
