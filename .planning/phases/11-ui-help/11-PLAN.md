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
  - internal/dashboard/page_help_test.go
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
    - "หน้าแรกของ home site มี section คู่มือภาษาไทย (id=\"thai-help\") ที่ list ลิงก์ทุก slug ที่ section == \"คู่มือภาษาไทย\" ใน cmd/xpay-home/docs-catalog.json (11 รายการ) — label = title จาก catalog ห้ามแต่งเอง, href ผ่าน guidePath แบบ root-relative ไม่携带 origin"
    - "หน้า console 4 หน้า (Payments/Providers/Apps/Settings) มี <p class=\"page-help\"> ลิงก์ คู่มือสำหรับหน้านี้ ชี้ {{.DocsBaseURL}}/docs/th-{console,providers,apps,settings} ตาม placement table ของ 11-UI-SPEC — ไม่มี origin hardcode, ไม่มี target=\"_blank\", ไม่มี anchor"
    - "XPAY_DOCS_BASE_URL ถูกอ่าน/validate/normalize ใน config.Load (default http://127.0.0.1:8051, ตัด trailing slash, รูปผิด = startup error fail-fast) และค่าส่งถึง view.DocsBaseURL ทุกครั้งก่อน render ผ่าน Config → a.cfg → dashboard.Options → renderWith"
    - "bun scripts/check-ui-doc-links.ts exit 0 — ครอบคลุม assertions ครบ 5 ข้อของ 11-UI-SPEC (href shape ไม่ hardcode origin, slug ∈ catalog section ไทย, ไฟล์ docs/th-*.md มีบนดิสก์, home hrefs root-relative, ครบ 4 slug ของ HELP-02) และมี CI wiring (frontend/package.json check:ui-links + scripts/ci.sh s_react)"
    - "gate ทั้ง 5 exit 0 พร้อมหลักฐาน command+exit+output จริงใน 11-VERIFICATION.md: bun scripts/check-ui-doc-links.ts, bun scripts/check-docs.ts, go test ./docs/ -count=1, bun run --cwd frontend typecheck, bun run --cwd frontend test:frontend"
    - "ห้ามแก้/revert/ลบไฟล์ implementation ใด ๆ ที่ concurrent run สร้างไว้ (งานแผนนี้ = verify/closure เท่านั้น); ห้ามแตะไฟล์ต้องห้าม pkg/hub/looseperms_test.go, paymux-thai/**, xpay-platform/**, .planning/STATE.md, .planning/ROADMAP.md, docs/UAT-CHECKLIST.md; ไม่มี secret ในไฟล์ที่แตะ; ไม่มี commit จากแผนนี้ (orchestrator commits)"
  artifacts:
    - path: ".planning/phases/11-ui-help/11-VERIFICATION.md"
      provides: "phase verification: 3 success criteria + REQ closure HELP-01..03 + command/exit evidence"
      contains: "Success Criteria"
    - path: "frontend/home/src/home.tsx + frontend/home/src/homepage.css + frontend/home/src/home.spec.tsx"
      provides: "HELP-01 — Thai overview บน home site (งานของ concurrent run — แผนนี้อ่านอย่างเดียว)"
      contains: "id=\"thai-help\""
    - path: "internal/config/config.go + internal/dashboard/dashboard.go + pkg/hub/xpay.go + web/templates/dash_{payments,providers,apps,settings}.html + web/static/css/dash.css"
      provides: "HELP-02 — contextual help links + XPAY_DOCS_BASE_URL pipeline (งานของ concurrent run — แผนนี้อ่านอย่างเดียว)"
      contains: "{{.DocsBaseURL}}/docs/th-"
    - path: "scripts/check-ui-doc-links.ts"
      provides: "HELP-03 — UI help link check 5 assertions + CI wiring"
      contains: "process.exitCode = 1"
  key_links:
    - from: "frontend/home/src/home.tsx"
      to: "cmd/xpay-home/docs-catalog.json"
      via: "frontend/home/src/docs/catalog.ts (guides + guidePath, filter section)"
      pattern: "guidePath\\(guide\\)"
    - from: "web/templates/dash_*.html"
      to: "internal/config/config.go"
      via: "{{.DocsBaseURL}} ← view.DocsBaseURL ← Options ← a.cfg.DocsBaseURL ← Load"
      pattern: "\\{\\{\\.DocsBaseURL\\}\\}"
    - from: "scripts/check-ui-doc-links.ts"
      to: "web/templates/dash_*.html + frontend/home/src/ + docs/th-*.md"
      via: "สแกน href รูป /docs/th-* แล้วเทียบกับ catalog + stat ไฟล์บนดิสก์"
      pattern: "docs/th-"
---

> **บันทึกข้อเท็จจริง (planner เขียนตามคำสั่ง orchestrator ตัวเลือก (a)):**
> 1. **งาน implement ทั้ง Phase 11 สร้างโดย concurrent session อื่น** (ไม่ใช่แผนนี้) — ณ ตอนที่คำสั่งวางแผนออก (ก่อน ~18:53 ของวัน 2026-12-13) ไฟล์ implementation ยัง *uncommitted* และยังไม่มี `11-VERIFICATION.md`
> 2. ณ **19:27:52 ทุกอย่างถูก commit เป็น `68011aa9 feat(help): Phase 11 Thai overview + contextual help + link check`** — รวม implementation ทั้งหมด, `internal/config/docsbase_test.go` + `internal/dashboard/page_help_test.go` (test ใหม่), `11-VERIFICATION.md` (ฉบับ concurrent session) และ `11-PLAN.md` ฉบับที่ session นั้นเขียนเอง; `11-VERIFICATION.md` ยังมี delta เล็ก 3 บรรทัด (ถ้อยความ G1) ที่ยังไม่ commit
> 3. **แผนนี้ (ฉบับ planner) ครอบคลุมงาน verify/closure เท่านั้น** — ทุก task เป็นการอ่าน/ตรวจ/assert เทียบ `11-UI-SPEC.md` + รัน gate + เขียนผลลง `11-VERIFICATION.md`; **ห้ามแก้/revert/stash ไฟล์ implementation ใด ๆ** (เป็นของ concurrent run)
> 4. commits ที่เกี่ยวข้องแต่อยู่นอกขอบเขตแผนนี้: `1f100041` (evidence-row fixes) และ `83fb9971` (MCP OAuth) — ไม่แตะ
> 5. Baseline ที่ planner รันเองแล้ว (2026-12-13): `bun scripts/check-ui-doc-links.ts` exit 0 · `bun scripts/check-docs.ts` exit 0 (33 guides) · `go test ./docs/ -count=1` exit 0 · `bun run --cwd frontend typecheck` exit 0 · `gofmt -l internal/config internal/dashboard pkg/hub` ว่าง · `go vet ./internal/config/ ./internal/dashboard/ ./pkg/hub/` exit 0 · `go test ./internal/config/ ./internal/dashboard/ -count=1` exit 0 · `bun run --cwd frontend test:frontend home/src` exit 0 (15/15) — ส่วน `test:frontend` เต็มรอบของ planner สองครั้งพลาดเพราะ worker-timeout ตอน load สูง (ดู task 4)

<objective>
ยืนยันและปิด Phase 11 (UI Help) — HELP-01 Thai overview บน home site, HELP-02 contextual help links ใน operator console 4 หน้าผ่านกลไก `XPAY_DOCS_BASE_URL` (locked decision ใน 11-UI-SPEC.md), HELP-03 link check ไร้ broken — โดยตรวจงานที่ลงใน tree แล้วเทียบกับ UI-SPEC ทุกข้อ รัน gate ครบ และบันทึกหลักฐาน真实的ลง 11-VERIFICATION.md
Purpose: ปิด requirements HELP-01..03 และเกณฑ์สำเร็จ 3 ข้อของ ROADMAP Phase 11 ด้วย executed evidence (กฎ coding-workflow: ทุก PASS ต้องมี command + exit + output)
Output: 11-VERIFICATION.md ฉบับรันจริง (แทน/อัปเดตฉบับที่มีอยู่ให้ตรงรอบที่รัน)
</objective>

<execution_context>
@$HOME/.claude/get-shit-done/workflows/execute-plan.md
</execution_context>

<context>
@.planning/ROADMAP.md
@.planning/REQUIREMENTS.md
@.planning/phases/11-ui-help/11-UI-SPEC.md
@.planning/phases/10-thai-usage-docs/10-VERIFICATION.md
@.planning/v1.1-MILESTONE-AUDIT.md
@AGENTS.md
@.agents/skills/coding-workflow/SKILL.md
@.agents/skills/qa-gates/SKILL.md
@.agents/skills/payment-invariants/SKILL.md

<interfaces>
<!-- สารบัญปัจจุบันใน tree (อ่านเท่านั้น — ใช้เป็น expected state ของ acceptance) -->
HELP-01 (frontend/home/src/home.tsx): import { guidePath, guides } from "./docs/catalog";
  const thaiGuides = guides.filter((guide) => guide.section === "คู่มือภาษาไทย");
  <section className="home-help" id="thai-help"> … <nav aria-label="คู่มือภาษาไทย" className="help-grid">
  … href={guidePath(guide)} … <SiteButton href="/docs" className="home-primary">ดูคู่มือภาษาไทยทั้งหมด …
HELP-01 CSS (frontend/home/src/homepage.css): .home-help { max-width:1320px; margin:auto; padding:64px 40px; … gap:24px }
  .home-help .help-grid { grid-template-columns: repeat(auto-fill, minmax(260px, 1fr)); gap:8px }
  .home-help .help-grid a { background: var(--home-panel); border:1px solid var(--home-line); font-size:14px }
  @media (max-width:760px) { .home-help { padding:40px 20px } }
HELP-01 test (frontend/home/src/home.spec.tsx): describe("Thai help overview (HELP-01)") — expect(thai.length).toBe(11),
  getByRole("navigation", { name: "คู่มือภาษาไทย" }), document.getElementById("thai-help"), CTA href "/docs"
HELP-02 pipeline: internal/config/config.go → Config.DocsBaseURL string (คอมเมนต์มี XPAY_DOCS_BASE_URL) + Load:
  docsBase := strings.TrimRight(get("XPAY_DOCS_BASE_URL", "http://127.0.0.1:8051"), "/")
  url.Parse → u.Host == "" หรือ (u.Scheme != "http" && u.Scheme != "https") → bad("XPAY_DOCS_BASE_URL must be an absolute http(s) URL")
  → internal/dashboard/dashboard.go: Options.DocsBaseURL string + view.DocsBaseURL string + renderWith: v.DocsBaseURL = d.o.DocsBaseURL
  → pkg/hub/xpay.go: DocsBaseURL: a.cfg.DocsBaseURL
HELP-02 templates (placement ตาม 11-UI-SPEC — บรรทัดปัจจุบัน):
  dash_payments.html:6  หลัง <p class="muted">Track each payment across your apps, providers and ledger.</p> →
    <p class="page-help"><a href="{{.DocsBaseURL}}/docs/th-console">คู่มือสำหรับหน้านี้</a></p>
  dash_providers.html:7 หลัง <p class="muted">Payment provider accounts, one per legal entity or provider login.</p> →
    <p class="page-help"><a href="{{.DocsBaseURL}}/docs/th-providers">คู่มือสำหรับหน้านี้</a></p>
  dash_apps.html:6      ใต้ <h1>Apps</h1> →
    <p class="page-help"><a href="{{.DocsBaseURL}}/docs/th-apps">คู่มือสำหรับหน้านี้</a></p>
  dash_settings.html:6  ใน <div> แรกของ <header class="settings-header"> หลัง <p class="muted">Control payment behavior for every app in this organization.</p> →
    <p class="page-help"><a href="{{.DocsBaseURL}}/docs/th-settings">คู่มือสำหรับหน้านี้</a></p>
HELP-02 CSS (web/static/css/dash.css): .page-help { font-size: 14px; margin: 8px 0 16px; } — ไม่ประกาศสี (inherit .dash-main a)
HELP-02 tests: internal/config/docsbase_test.go (TestDocsBaseURL), internal/dashboard/page_help_test.go
  (TestPageHelpLinks, TestPageHelpDefaultBase)
HELP-03 (scripts/check-ui-doc-links.ts): HELP_TEMPLATES = 4 ไฟล์ template; DOC_BASE = "{{.DocsBaseURL}}" + HELP_HREF regex;
  TEMPLATE_PAGE_HELP regex; THAI_SECTION = "คู่มือภาษาไทย"; REQUIRED_TEMPLATE_SLUGS = [th-console, th-providers, th-apps, th-settings];
  สแกน href=["'`](\/?docs\/th-[a-z0-9-]+)["'`] ใน frontend/home/src/**/*.tsx + จับ root-relative; stat docs/${slug}.md;
  error รูป ${file}:${index + 1}: …; exit path: process.exitCode = 1; ผลเมื่อผ่าน:
  "Checked 4 UI help links across 4 templates and home TSX: shape, catalog membership, files on disk, all 4 HELP-02 slugs present."
CI wiring: frontend/package.json → "check:ui-links": "cd .. && bun scripts/check-ui-doc-links.ts";
  scripts/ci.sh s_react → bun run --cwd frontend check:ui-links (ระหว่าง check:docs กับ test:frontend)
Copy contract (locked — เฉพาะที่ต้อง assert): section-note คู่มือภาษาไทย · h2 เริ่มต้นใช้งาน<br>ด้วยคู่มือภาษาไทย ·
  body คู่มือใช้งานครบทุกพื้นที่ ตั้งค่า สร้างและตรวจผล payment ไปจนถึงแก้ปัญหา — เขียนเป็นขั้นตอนสำหรับผู้ใช้คนไทย ·
  CTA ดูคู่มือภาษาไทยทั้งหมด → /docs · HELP-02 label คู่มือสำหรับหน้านี้ (คงที่ทั้ง 4 หน้า)
Known flakiness: `bun run --cwd frontend test:frontend` ตอน load สูง (qemu + concurrent workers) อาจพลาดด้วย
  "[vitest-pool] Timeout waiting for worker to respond" — ไม่ใช่ assertion failure; ให้รอเครื่องว่างแล้วรันซ้ำ (สังเกตจริง 2026-12-13 18:54/19:10 ของ planner; รอบของ concurrent session ผ่าน 439/439)
</interfaces>
</context>

<tasks>

<task type="auto">
  <name>Task 1: ตรวจ HELP-01 (Thai overview บน home site) เทียบ 11-UI-SPEC</name>
  <files>frontend/home/src/home.tsx, frontend/home/src/homepage.css, frontend/home/src/home.spec.tsx</files>
  <read_first>frontend/home/src/home.tsx (ไฟล์เป้าหมาย — อ่านอย่างเดียว), frontend/home/src/homepage.css, frontend/home/src/home.spec.tsx, .planning/phases/11-ui-help/11-UI-SPEC.md (สัญญา design: Contract HELP-01 + Copywriting/Spacing/Typography/Color + Assumptions ข้อ 7), frontend/home/src/docs/catalog.ts, cmd/xpay-home/docs-catalog.json</read_first>
  <action>งานตรวจอย่างเดียว — ห้ามแก้/revert ไฟล์ทั้งสาม (เป็นของ concurrent run) อ่านเทียบ section จริงกับ 11-UI-SPEC: (1) structure/position ระหว่าง home-developer กับ home-closing, anatomy 4 ส่วน (section-note, h2 มี br, p คำอธิบาย, nav + CTA), (2) ข้อความ copy ทุกจุดตรงตามตาราง Copywriting Contract ตามตัวอักษร, (3) hard rules: ไม่มี dangerouslySetInnerHTML, ลิงก์เป็น &lt;a&gt; ธรรมดา focusable, ไม่มี fixed width ที่ overflow ที่ 360px, (4) ค่า CSS/typography/color ทุกแถวกับตาราง Spacing/Typography/Color — ทำตารางเทียบ (ค่าใน UI-SPEC ↔ ค่าจริงในไฟล์) แล้วส่งต่อ task 4 ให้บันทึกทุกจุดที่คลาดเคลื่อนเป็น findings โดยไม่แก้ไข รันชุด assertion ใน acceptance ด้วย grep จริง</action>
  <acceptance_criteria>
- `grep -n 'id="thai-help"' frontend/home/src/home.tsx` → exit 0 (พบอย่างน้อย 1 บรรทัด)
- `grep -n 'className="home-help"' frontend/home/src/home.tsx` → exit 0 และ `grep -n 'aria-label="คู่มือภาษาไทย"' frontend/home/src/home.tsx` → exit 0
- `grep -n 'import { guidePath, guides } from "./docs/catalog"' frontend/home/src/home.tsx` → exit 0 และ `grep -n 'guide.section === "คู่มือภาษาไทย"' frontend/home/src/home.tsx` → exit 0 (list มาจาก catalog ไม่ hardcode slug)
- `grep -n 'href={guidePath(guide)}' frontend/home/src/home.tsx` → exit 0
- copy verbatim ปรากฏใน home.tsx: `เริ่มต้นใช้งาน`, `ด้วยคู่มือภาษาไทย`, `คู่มือใช้งานครบทุกพื้นที่ ตั้งค่า สร้างและตรวจผล payment ไปจนถึงแก้ปัญหา` และ `ดูคู่มือภาษาไทยทั้งหมด` (grep ตัวใดตัวหนึ่ง exit 1 = FAIL)
- `grep -c 'dangerouslySetInnerHTML' frontend/home/src/home.tsx` → ผลเป็น 0 (grep exit 1)
- `grep -n 'padding: 64px 40px' frontend/home/src/homepage.css` → exit 0 และ `grep -n 'minmax(260px, 1fr)' frontend/home/src/homepage.css` → exit 0 และในบล็อก `@media (max-width: 760px)` ของ homepage.css มี `padding: 40px 20px` สำหรับ `.home-help` (`grep -A3 '@media (max-width: 760px)' frontend/home/src/homepage.css | head -5` เห็น `.home-help`)
- `grep -n 'describe("Thai help overview (HELP-01)"' frontend/home/src/home.spec.tsx` → exit 0 พร้อม `expect(thai.length).toBe(11)` และ `document.getElementById("thai-help")` และ CTA `href` = `/docs` (grep แต่ละตัว exit 0)
- ตารางเทียบค่า UI-SPEC ↔ ไฟล์จริง (ช่วย task 4) ถูกจัดทำครบ 4 มิติ (Copywriting/Visuals/Color/Typography+Spacing) ไม่ว่าผลจะพบหรือไม่พบจุดคลาดเคลื่อน
  </acceptance_criteria>
  <verify>
    <automated>grep assertions ทุกข้อด้านบน + bun run --cwd frontend test:frontend home/src (exit 0, รวมเคส "lists every Thai catalog guide as a relative document link")</automated>
  </verify>
</task>

<task type="auto">
  <name>Task 2: ตรวจ HELP-02 (console help links + XPAY_DOCS_BASE_URL pipeline) เทียบ 11-UI-SPEC</name>
  <files>internal/config/config.go, internal/config/docsbase_test.go, internal/dashboard/dashboard.go, internal/dashboard/page_help_test.go, pkg/hub/xpay.go, web/templates/dash_payments.html, web/templates/dash_providers.html, web/templates/dash_apps.html, web/templates/dash_settings.html, web/static/css/dash.css</files>
  <read_first>internal/config/config.go (เป้าหมาย — อ่านอย่างเดียว), internal/dashboard/dashboard.go, pkg/hub/xpay.go (สายส่ง DocsBaseURL — ห้ามแก้), web/templates/dash_payments.html, web/templates/dash_providers.html, web/templates/dash_apps.html, web/templates/dash_settings.html, web/static/css/dash.css, internal/config/docsbase_test.go, internal/dashboard/page_help_test.go, .planning/phases/11-ui-help/11-UI-SPEC.md (Contract HELP-02: locked mechanism + placement table + error state)</read_first>
  <action>งานตรวจอย่างเดียว — ห้ามแก้/revert ไฟล์ทั้งหมด (เป็นของ concurrent run) ยืนยันสายข้อมูลครบตาม locked decision: config.Load parse/validate/normalize `XPAY_DOCS_BASE_URL` → `Config.DocsBaseURL` → `a.cfg` → `dashboard.Options.DocsBaseURL` → `renderWith` เติม `view.DocsBaseURL` → template `{{.DocsBaseURL}}` ทั้ง 4 หน้า; ตรวจ placement ทีละหน้าตามตารางของ UI-SPEC (บรรทัด/บริบทรอบ page-help ต้องตรง), label คงที่ `คู่มือสำหรับหน้านี้`, ไม่มี `target="_blank"`, ไม่มี anchor หลัง slug, ไม่มี origin hardcode; ตรวจ `.page-help` ใน dash.css มีเฉพาะ `font-size: 14px; margin: 8px 0 16px;` ไม่ประกาศสีใหม่; ตรวจ test ใหม่ 2 ไฟล์มีเคสที่อ้าง; รัน gofmt/vet/go test; จัดตารางเทียบ placement/typography/label กับ UI-SPEC ส่งต่อ task 4 เป็น findings</action>
  <acceptance_criteria>
- `grep -n 'DocsBaseURL string' internal/config/config.go` → exit 0 (มีทั้ง field ใน Config) และ `grep -n 'XPAY_DOCS_BASE_URL' internal/config/config.go` → exit 0
- `grep -n '"http://127.0.0.1:8051"' internal/config/config.go` → exit 0 (default ตาม locked decision) และ `grep -n 'bad("XPAY_DOCS_BASE_URL must be an absolute http(s) URL")' internal/config/config.go` → exit 0 (fail-fast) และ `grep -n 'strings.TrimRight' internal/config/config.go` → exit 0 (normalize trailing slash) และ `grep -n '(u.Scheme != "http" && u.Scheme != "https")' internal/config/config.go` → exit 0
- `grep -n 'DocsBaseURL string' internal/dashboard/dashboard.go` → exit 0 อย่างน้อย 2 ตำแหน่ง (Options + view) และ `grep -n 'v.DocsBaseURL = d.o.DocsBaseURL' internal/dashboard/dashboard.go` → exit 0
- `grep -n 'DocsBaseURL: a.cfg.DocsBaseURL' pkg/hub/xpay.go` → exit 0
- `grep -rn 'TestDocsBaseURL' internal/config/docsbase_test.go` → exit 0 และ `grep -rn 'TestPageHelpLinks\|TestPageHelpDefaultBase' internal/dashboard/page_help_test.go` → exit 0
- `grep -A1 'Track each payment across your apps, providers and ledger.' web/templates/dash_payments.html | grep -c 'page-help'` → 1 และ line นั้นเป็น `href="{{.DocsBaseURL}}/docs/th-console">คู่มือสำหรับหน้านี้` (grep เฉพาะ string `{{.DocsBaseURL}}/docs/th-console">คู่มือสำหรับหน้านี้` exit 0)
- `grep -A1 'Payment provider accounts, one per legal entity or provider login.' web/templates/dash_providers.html | grep -c 'page-help'` → 1 และมี `{{.DocsBaseURL}}/docs/th-providers">คู่มือสำหรับหน้านี้`
- `grep -A1 '<h1>Apps</h1>' web/templates/dash_apps.html | grep -c 'page-help'` → 1 และมี `{{.DocsBaseURL}}/docs/th-apps">คู่มือสำหรับหน้านี้`
- `grep -c 'Control payment behavior for every app in this organization.</p><p class="page-help"><a href="{{.DocsBaseURL}}/docs/th-settings">คู่มือสำหรับหน้านี้</a></p>' web/templates/dash_settings.html` → 1
- `grep -n 'page-help' web/templates/dash_payments.html web/templates/dash_providers.html web/templates/dash_apps.html web/templates/dash_settings.html | grep -E 'https?://'` → exit 1 (ไม่มี origin hardcode ในลิงก์ช่วยเหลือ) และ `grep -n 'page-help.*target="_blank"' web/templates/dash_*.html` → exit 1 และ `grep -n 'page-help.*#"' web/templates/dash_*.html` → exit 1 (ไม่มี anchor)
- `grep -A3 '^\.page-help' web/static/css/dash.css` เห็น `font-size: 14px;` และ `margin: 8px 0 16px;` และไม่มี `color` ใน 3 บรรทัดนั้น
- `gofmt -l internal/config internal/dashboard pkg/hub/xpay.go` → output ว่างเปล่า
- `go vet ./internal/config/ ./internal/dashboard/ ./pkg/hub/` → exit 0
- `go test ./internal/config/ ./internal/dashboard/ ./docs/ -count=1` → exit 0 (baseline ของ planner: config ok 0.607s, dashboard ok 18.8s, docs ok)
- ตารางเทียบ placement/typography/label ของหน้าทั้ง 4 กับ UI-SPEC ถูกจัดทำครบ (ส่งต่อ task 4)
  </acceptance_criteria>
  <verify>
    <automated>gofmt -l internal/config internal/dashboard pkg/hub/xpay.go && go vet ./internal/config/ ./internal/dashboard/ ./pkg/hub/ && go test ./internal/config/ ./internal/dashboard/ ./docs/ -count=1</automated>
  </verify>
</task>

<task type="auto">
  <name>Task 3: ตรวจ HELP-03 (check script + CI wiring) ครบ 5 assertions ของ UI-SPEC</name>
  <files>scripts/check-ui-doc-links.ts, frontend/package.json, scripts/ci.sh</files>
  <read_first>scripts/check-ui-doc-links.ts (เป้าหมาย — อ่านอย่างเดียว), scripts/check-docs.ts (แบบแผนสคริปต์ที่ต้องสืบทอด), frontend/package.json, scripts/ci.sh, .planning/phases/11-ui-help/11-UI-SPEC.md (Contract HELP-03 — 5 ข้อ), cmd/xpay-home/docs-catalog.json</read_first>
  <action>งานตรวจอย่างเดียว — ห้ามแก้/revert ไฟล์ทั้งสาม แมปโค้ดสคริปต์กับ assertions ทั้ง 5 ข้อของ UI-SPEC ทีละข้อ (1 href shape ใน 4 template + จับ hardcode origin + จับ href ขาด {{.DocsBaseURL}}, 2 slug ∈ catalog section "คู่มือภาษาไทย" ทั้งจาก template และ home TSX, 3 no 404 = slug ∈ catalog (⇒ route ลงทะเบียนใน cmd/xpay-home/main.go pages map จาก catalog เดิม) + stat ไฟล์ docs/th-{slug}.md, 4 home hrefs root-relative + slug ∈ catalog, 5 ครบ 4 slug จากตาราง HELP-02), ยืนยัน error format `ไฟล์:บรรทัด` และ exit 1, ยืนยัน CI wiring ทั้ง 2 จุด, รันสคริปต์จริงทั้งตัวนี้และ check-docs.ts</action>
  <acceptance_criteria>
- `grep -n 'HELP_TEMPLATES' scripts/check-ui-doc-links.ts` → exit 0 และ list มีครบทั้ง `dash_payments.html`, `dash_providers.html`, `dash_apps.html`, `dash_settings.html` (grep ทีละชื่อ exit 0)
- `grep -n 'DOC_BASE = "{{.DocsBaseURL}}"' scripts/check-ui-doc-links.ts` → exit 0 (หรือ `grep -n '{{.DocsBaseURL}}' scripts/check-ui-doc-links.ts` exit 0) และ `grep -n 'HELP_HREF' scripts/check-ui-doc-links.ts` → exit 0 (regex รูป /docs/th-[a-z0-9-]+)
- `grep -n 'THAI_SECTION = "คู่มือภาษาไทย"' scripts/check-ui-doc-links.ts` → exit 0
- `grep -n 'th-console' scripts/check-ui-doc-links.ts` และ `th-providers` / `th-apps` / `th-settings` → exit 0 ทั้งสี่ (REQUIRED_TEMPLATE_SLUGS ครบ)
- `grep -n 'stat(' scripts/check-ui-doc-links.ts` → exit 0 และ `grep -n 'docs/${slug}.md' scripts/check-ui-doc-links.ts` → exit 0 (assertion ข้อ 3)
- `grep -n 'href=\["'"'"'`]\(\\/?docs\/th-' scripts/check-ui-doc-links.ts` หรือ `grep -n 'docs\/th-\[a-z0-9-\]' scripts/check-ui-doc-links.ts` → exit 0 (สแกน home TSX) และมี check root-relative (`must be root-relative`) → exit 0
- `grep -n 'process.exitCode = 1' scripts/check-ui-doc-links.ts` → exit 0 และ `grep -n '${file}:${index + 1}' scripts/check-ui-doc-links.ts` → exit 0 (error รูป ไฟล์:บรรทัด)
- `grep -n '"check:ui-links": "cd .. && bun scripts/check-ui-doc-links.ts"' frontend/package.json` → exit 0
- `grep -n 'bun run --cwd frontend check:ui-links' scripts/ci.sh` → exit 0 (อยู่ในฟังก์ชัน s_react ระหว่าง check:docs กับ test:frontend)
- `bun scripts/check-ui-doc-links.ts` → exit 0 และ output มี `Checked 4 UI help links` และ `all 4 HELP-02 slugs present`
- `bun scripts/check-docs.ts` → exit 0 และ output `Checked 33 public guides` (gate เดิมไม่ถูกแทนที่)
  </acceptance_criteria>
  <verify>
    <automated>bun scripts/check-ui-doc-links.ts && bun scripts/check-docs.ts</automated>
  </verify>
</task>

<task type="auto">
  <name>Task 4: รัน gate ครบ 5 ตัว + เขียน/อัปเดต 11-VERIFICATION.md</name>
  <files>.planning/phases/11-ui-help/11-VERIFICATION.md</files>
  <read_first>.planning/phases/10-thai-usage-docs/10-VERIFICATION.md (โครงรายงานที่ต้อง follow), .planning/phases/11-ui-help/11-UI-SPEC.md, .planning/phases/11-ui-help/11-PLAN.md (ไฟล์นี้), .agents/skills/qa-gates/SKILL.md, .agents/skills/coding-workflow/SKILL.md, .planning/ROADMAP.md (เกณฑ์สำเร็จ Phase 11), รายงาน 11-VERIFICATION.md ฉบับปัจจุบันใน tree (ถ้ามี — อ่านก่อนตัดสินใจแทนที่)</read_first>
  <action>รัน gate ทั้ง 5 (คำสั่งด้านล่าง) บันทึก command + exit code + output จริงทุกแถว รวม evidence สนับสนุนจาก task 2 (gofmt/vet/go test) ถ้าเพิ่งรันในรอบเดียวกัน แล้วเขียน/แทนที่เนื้อหา .planning/phases/11-ui-help/11-VERIFICATION.md ตามโครงของ 10-VERIFICATION.md: หัวข้อ (Phase Goal, Verified วันที่, Status), ตาราง Success Criteria 3 ข้อของ ROADMAP (1 Home site shows Thai overview with links to usage docs / 2 Console pages show contextual help links (Payments, Providers, Apps, Settings) / 3 Link check passes with zero broken links) → ผล + หลักฐาน, ตาราง Requirement IDs (HELP-01, HELP-02, HELP-03 → CLOSED + evidence), ตารางคำสั่ง+exit+output ครบทุกคำสั่งที่รัน, ส่วน findings = ตารางเทียบ UI-SPEC จาก task 1-2 (จุดคลาดเคลื่อนถ้ามี บันทึกตรง ๆ ไม่แก้โค้ด), หมายเหตุ provenance (งาน implement มาจาก concurrent run, commit 68011aa9, ขอบเขตที่จงใจไม่ทำ) และงานค้าง (เช่น coverage re-run เมื่อเครื่องว่าง) ห้าม commit ทุกกรณี (orchestrator เป็นคน commit) ถ้า `bun run --cwd frontend test:frontend` ล้มด้วย `[vitest-pool] Timeout waiting for worker to respond` ให้ถือเป็น flakiness ตอนโหลดสูง: รอเครื่องว่างแล้วรันซ้ำ 1 ครั้ง บันทึกรอบที่ใช้อ้างอิง; ถ้า FAIL จริง (assertion/compile) ให้หยุด บันทึก raw output + exit ลงรายงาน ห้ามแก้ไฟล์ implementation แล้วรายงานสถานะตาม coding-workflow (FAIL → STOP → ROOT CAUSE → รายงาน)</action>
  <acceptance_criteria>
- `bun scripts/check-ui-doc-links.ts` → exit 0 (บันทึกในรายงาน)
- `bun scripts/check-docs.ts` → exit 0 (output มี `Checked 33 public guides`)
- `go test ./docs/ -count=1` → exit 0
- `bun run --cwd frontend typecheck` → exit 0
- `bun run --cwd frontend test:frontend` → exit 0 (ถ้าชน worker-timeout ตอน load สูง ให้รันซ้ำจนได้รอบที่สมบูรณ์ และบันทึกว่าใช้รอบไหนเป็นหลักฐาน; ถ้า FAIL จริงให้บันทึก raw output ตรง ๆ ตาม action)
- `.planning/phases/11-ui-help/11-VERIFICATION.md` มี: บรรทัด `Status` ที่ระบุผล, ตาราง Success Criteria ที่มี 3 แถวครบทั้งเกณฑ์ของ ROADMAP, ตาราง Requirement IDs ที่มีแถว `HELP-01`, `HELP-02`, `HELP-03`, ตารางคำสั่งที่มีครบทั้ง 5 gate พร้อมคอลัมน์ exit code, ส่วน findings/note ที่กล่าวถึง provenance (มีข้อความ `68011aa9` หรือ `concurrent run`) และมีผลการเทียบ UI-SPEC (พบหรือไม่พบจุดคลาดเคลื่อน)
- ไม่มีการแก้/revert/stash ไฟล์ implementation ใด ๆ ในงานของแผนนี้ (`git status --porcelain` ไม่แสดงไฟล์ implementation เปลี่ยนแปลงเพิ่มจากสภาพก่อน task 1) และไม่มีไฟล์ใหม่ถูกสร้างนอก `.planning/phases/11-ui-help/`
- ไม่มี commit จากแผนนี้ (ไม่เกิด commit ใหม่ที่มี trailer Co-authored-by/Signed-off-by/Generated-by — .githooks/commit-msg กันอยู่แล้ว)
  </acceptance_criteria>
  <verify>
    <automated>bun scripts/check-ui-doc-links.ts && bun scripts/check-docs.ts && go test ./docs/ -count=1 && bun run --cwd frontend typecheck && bun run --cwd frontend test:frontend</automated>
  </verify>
</task>

</tasks>

<threat_model>
## Trust Boundaries

| Boundary | Description |
|----------|-------------|
| config env → config.Load | ค่า `XPAY_DOCS_BASE_URL` จาก environment/.env เป็น untrusted input ที่เข้าสู่กระบวนการ |
| template render → browser | ค่า DocsBaseURL + slug ถูกฝังลง href ที่ผู้ใช้คลิกได้ใน console และ home site |
| home site JSX → browser | ชื่อ/ลิงก์จาก docs-catalog.json ถูก render เป็น DOM |

## STRIDE Threat Register

| Threat ID | Category | Component | Disposition | Mitigation Plan |
|-----------|----------|-----------|-------------|-----------------|
| T-11-01 | Tampering (XSS) | frontend/home/src/home.tsx, web/templates/dash_*.html | mitigate | **มีใน tree แล้ว — task 1/2 ยืนยัน:** home ใช้ JSX text + catalog title เท่านั้น ไม่มี `dangerouslySetInnerHTML` (assertion: grep exit 1); console ใช้ Go html/template ซึ่ง escape อัตโนมัติทั้ง attribute และ text; ไม่มีช่องฝัง HTML จากรายการคู่มือ |
| T-11-02 | Tampering (URL injection) | internal/config/config.go (`XPAY_DOCS_BASE_URL`) | mitigate | **มีใน tree แล้ว — task 2 ยืนยัน:** Load ตรวจ `url.Parse` + `u.Host != ""` + scheme `http|https` แล้ว `bad(...)` fail-fast ที่ startup (รวมกับ config errors อื่น), normalize ด้วย `strings.TrimRight(…, "/")` ก่อนส่งเข้า template; html/template escape href ซ้ำอีกชั้น; `go test ./internal/config/` (รวม TestDocsBaseURL) exit 0 |
| T-11-03 | Elevation (open-redirect-ish / external link exposure) | console help links + home help links | mitigate | **มีใน tree แล้ว — task 3 ยืนยันด้วย check:** href สร้างจาก `{{.DocsBaseURL}}/docs/th-{slug}` เท่านั้น (fixed path, document-level, ไม่มี anchor), same-tab ไม่มี `target="_blank"`, ลิงก์ชี้เฉพาะ docs base ที่ตั้งค่าไว้; `check-ui-doc-links.ts` กัน regression: จับ hardcode `http(s)://`, บังคับ root-relative ฝั่ง home, บังคับ slug ∈ catalog section ไทย + ไฟล์มีจริงบนดิสก์ |
| T-11-04 | Info disclosure (secrets) | templates, check script, plan/verification docs | accept | เนื้อหาเป็น static text/URL เท่านั้น ไม่มี credential/PII ให้รั่ว; ไม่มี env value จริงถูกฝังในรายงาน (ค่า default เป็น local origin); ตรวจซ้ำด้วย grep secret pattern ในระหว่าง verify — ไม่พบ = ยืนยัน, พบ = รายงานตรง ๆ |
| T-11-SC | Tampering (supply chain) | frontend/package.json, scripts/ci.sh | mitigate | **ไม่มี package ใหม่ทั้งสิ้น:** package.json เพิ่มเฉพาะบรรทัด script `check:ui-links` (ไม่แตะ dependencies/devDependencies), ci.sh เพิ่มเฉพาะบรรทัดเรียก script ที่มีอยู่, สคริปต์ใหม่ใช้เฉพาะ `node:fs/promises` + `node:path` แบบเดียวกับ check-docs.ts — ไม่มี `bun install`/`npm install` ใน phase นี้ (ไม่ต้องใช้ package legitimacy checkpoint) |
</threat_model>

<verification>
รันครบแล้วบันทึก command + exit + output จริงใน 11-VERIFICATION.md:
1. `bun scripts/check-ui-doc-links.ts` → exit 0 (HELP-03 gate ใหม่)
2. `bun scripts/check-docs.ts` → exit 0 (`Checked 33 public guides`)
3. `go test ./docs/ -count=1` → exit 0
4. `bun run --cwd frontend typecheck` → exit 0
5. `bun run --cwd frontend test:frontend` → exit 0 (รันซ้ำได้ 1 ครั้งถ้าชน worker-timeout ตอนโหลดสูง — บันทึกว่าใช้รอบไหน)
Evidence สนับสนุน: `gofmt -l internal/config internal/dashboard pkg/hub/xpay.go` ว่าง · `go vet ./internal/config/ ./internal/dashboard/ ./pkg/hub/` exit 0 · `go test ./internal/config/ ./internal/dashboard/ -count=1` exit 0 · `bun run --cwd frontend test:frontend home/src` exit 0
Source assertions ครบตาม task 1-3 (grep ทุกข้อใน acceptance_criteria)
Human check (ไม่บังคับ gate): เปิดหน้าแรกเห็น section คู่มือภาษาไทย 11 ลิงก์ + CTA; เปิดหน้า Payments/Providers/Apps/Settings เห็น "คู่มือสำหรับหน้านี้" ใต้หัวข้อ — ถ้าทำได้ให้บันทึกเป็นข้อมูลเสริมในรายงาน ไม่ใช่เงื่อนไขผ่าน
</verification>

<success_criteria>
1. Success criterion 1 ของ ROADMAP (Home site shows Thai overview with links to usage docs) = PASS เมื่อ task 1 ผ่านครบทุก assertion + vitest exit 0
2. Success criterion 2 (Console pages show contextual help links: Payments, Providers, Apps, Settings) = PASS เมื่อ task 2 ผ่านครบทุก assertion (4 หน้า/4 slug/placement ตรงตาราง)
3. Success criterion 3 (Link check passes with zero broken links) = PASS เมื่อ task 3 + gate ข้อ 1-2 exit 0
4. REQ HELP-01, HELP-02, HELP-03 ปิดเป็น CLOSED ในตาราง Requirement IDs ของ 11-VERIFICATION.md พร้อม evidence ที่อ้างคำสั่งจริง
5. ไม่มีไฟล์ implementation ถูกแก้/revert โดยงานของแผนนี้, ไม่มีไฟล์ต้องห้ามถูกแตะ, ไม่มี commit จากแผนนี้, ไม่มี secret ในไฟล์ที่เขียน
</success_criteria>

<output>
สร้าง/แทนที่ `.planning/phases/11-ui-help/11-VERIFICATION.md` (งาน task 4) — สรุปผลรันจริงตามโครง 10-VERIFICATION.md
SUMMARY (11-SUMMARY.md) ถ้า execute-phase ตาม convention กำหนดให้สร้าง — ไม่ได้สั่งไว้ในแผนนี้
ไม่มี commit จากแผนนี้ — orchestrator commits
</output>
