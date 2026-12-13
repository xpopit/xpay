---
phase: 11-ui-help
plan: 01
type: execute
wave: 1
depends_on:
  - 10-thai-usage-docs
files_modified:
  - frontend/home/src/home.tsx
  - frontend/home/src/homepage.css
  - frontend/home/src/home.spec.tsx
  - internal/config/config.go
  - internal/config/docsbase_test.go
  - internal/dashboard/dashboard.go
  - pkg/hub/xpay.go
  - web/templates/dash_payments.html
  - web/templates/dash_providers.html
  - web/templates/dash_apps.html
  - web/templates/dash_settings.html
  - web/static/css/dash.css
  - scripts/check-ui-doc-links.ts
  - frontend/package.json
  - scripts/ci.sh
  - .planning/phases/11-ui-help/11-VERIFICATION.md
autonomous: true
requirements:
  - HELP-01
  - HELP-02
  - HELP-03
must_haves:
  truths:
    - " หน้าแรกของ home site มี section คู่มือภาษาไทย (id=thai-help) ที่ list ลิงก์จาก cmd/xpay-home/docs-catalog.json ทุก slug ที่ section == คู่มือภาษาไทย (11 รายการ) — label = title จาก catalog ห้ามแต่งเอง, href = /docs/{slug} relative"
    - " หน้า console 4 หน้า (Payments/Providers/Apps/Settings) มี <p class=\"page-help\"> ลิงก์ absolute ไป home site รูป {{.DocsBaseURL}}/docs/th-{slug} — ไม่ hardcode origin ใน template, label คงที่ คู่มือสำหรับหน้านี้"
    - " XPAY_DOCS_BASE_URL อ่านใน config.Load (default http://127.0.0.1:8051, ตัด trailing slash, ผิดรูป = startup error) และส่งผ่าน dashboard Options → view.DocsBaseURL ทุก render"
    - " bun scripts/check-ui-doc-links.ts exit 0 — ตรวจ 5 assertions (href shape/ไม่ hardcode origin, slug ∈ catalog section ไทย, ไฟล์ docs/th-*.md มีบนดิสก์, home hrefs relative, ครบ 4 slug ของ HELP-02)"
    - " ผ่าน gate: go test ./internal/config/ ./internal/dashboard/ ./docs/ ./cmd/xpay-home/ และ bun typecheck + check:docs + check:ui-links + test:frontend + build (exit 0 ทุกอัน)"
    - " ห้ามแตะไฟล์ต้องห้าม: pkg/hub/looseperms_test.go, paymux-thai/**, xpay-platform/**, .planning/STATE.md, .planning/ROADMAP.md; ไม่มี dangerouslySetInnerHTML; ไม่มี anchor ในลิงก์ช่วยเหลือ"
  artifacts:
    - path: "frontend/home/src/home.tsx + homepage.css"
      provides: "HELP-01 — Thai overview บน home site"
      contains: "section.home-help + nav 11 ลิงก์จาก catalog + CTA"
    - path: "web/templates/dash_{payments,providers,apps,settings}.html + internal/config + internal/dashboard"
      provides: "HELP-02 — contextual help links ใน console"
      contains: "page-help + DocsBaseURL pipeline"
    - path: "scripts/check-ui-doc-links.ts"
      provides: "HELP-03 — UI link check"
      contains: "5 assertions, exit 1 พร้อม file:line"
  key_links:
    - from: "frontend/home/src/home.tsx"
      to: "cmd/xpay-home/docs-catalog.json"
      via: "frontend/home/src/docs/catalog.ts (guides.filter section)"
      pattern: "คู่มือภาษาไทย"
    - from: "web/templates/dash_*.html"
      to: "docs/th-*.md"
      via: "{{.DocsBaseURL}}/docs/th-{slug} บน home site origin"
      pattern: "DocsBaseURL.*th-[a-z]+"
---
<objective>
ปิด Phase 11 (UI Help): HELP-01 เพิ่ม Thai overview help บน home site
(ลิงก์ทุกฉบับจาก catalog), HELP-02 เพิ่ม contextual help links ใน operator
console 4 หน้าผ่านกลไก XPAY_DOCS_BASE_URL (locked decision ใน 11-UI-SPEC.md),
HELP-03 เพิ่ม check ยืนยันว่า UI help links ทุกอัน resolve ไม่มี 404
Purpose: เกณฑ์สำเร็จ 3 ข้อของ ROADMAP Phase 11 + REQUIREMENTS HELP-01..03
Output: code ข้างบน + 11-VERIFICATION.md (command + exit จริง)
</objective>
<context>
@.planning/ROADMAP.md
@.planning/REQUIREMENTS.md
@.planning/phases/11-ui-help/11-UI-SPEC.md
@cmd/xpay-home/docs-catalog.json
@scripts/check-docs.ts
@AGENTS.md
</context>
<tasks>
1. HELP-01: เพิ่ม `<section className="home-help" id="thai-help">` ใน
   frontend/home/src/home.tsx ระหว่าง home-developer กับ home-closing —
   nav สร้างจาก guides.filter(section == "คู่มือภาษาไทย") ผ่าน guidePath
   (ไม่ hardcode slug), CTA SiteButton → /docs, CSS .home-help ใน
   homepage.css (padding 64/40 → 40/20 ที่ ≤760px, grid minmax(260px,1fr),
   tokens --home-panel/--home-line), vitest case ใน home.spec.tsx
2. HELP-02: XPAY_DOCS_BASE_URL ใน internal/config/config.go (default
   http://127.0.0.1:8051, validate absolute http(s), ตัด trailing /) →
   Options.DocsBaseURL → renderWith → view.DocsBaseURL; แทรก
   `<p class="page-help"><a href="{{.DocsBaseURL}}/docs/th-{slug}">คู่มือสำหรับหน้านี้</a></p>`
   ใน dash_payments (th-console), dash_providers (th-providers),
   dash_apps (th-apps), dash_settings (th-settings); .page-help ใน dash.css;
   config test ใน docsbase_test.go
3. HELP-03: scripts/check-ui-doc-links.ts (5 assertions ตาม 11-UI-SPEC) +
   script check:ui-links ใน frontend/package.json + บรรทัดใน scripts/ci.sh s_react
4. VERIFY: go test 4 packages, bun typecheck/check:docs/check:ui-links/
   test:frontend/build, บันทึก command+exit ลง 11-VERIFICATION.md
</tasks>
<acceptance_criteria>
- HELP-01: section ปรากฏในหน้าแรก + ลิงก์ 11 รายการชี้ /docs/th-* ทุกฉบับ
- HELP-02: หน้า console 4 หน้ามีลิงก์ช่วยเหลือ + config ผิดรูปทำให้ startup fail
- HELP-03: check-ui-doc-links exit 0 และจับ regression hardcode origin ได้ (fail ระบุ file:line)
- ไม่มี gate ใหม่ FAIL: คำสั่ง verify ทุกตัว exit 0
</acceptance_criteria>
<verify>
  <automated>bun run --cwd frontend check:ui-links && go test ./internal/config/ ./internal/dashboard/ ./docs/ ./cmd/xpay-home/ -count=1</automated>
  <manual>เปิดหน้าแรก (home) เห็น section คู่มือภาษาไทย 11 ลิงก์; เปิดหน้า Payments/Providers/Apps/Settings เห็น คู่มือสำหรับหน้านี้ ใต้หัวข้อ</manual>
</verify>
