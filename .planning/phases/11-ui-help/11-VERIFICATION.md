---
phase: 11-ui-help
verified: 2026-12-13
status: passed
score: 3/3 success criteria met; 3/3 requirement IDs closed
overrides_applied: 0
re_verification: false
---
# Phase 11: UI Help — Verification Report
**Phase Goal:** Thai overview help บน home site + contextual help links ใน operator console + link check ที่ยืนยันว่าลิงก์ resolve (ROADMAP Track C Phase 11)

**Verified:** 2026-12-13 · branch `checkpoint/baseline-gitmodules-ci` · implement ตาม `11-UI-SPEC.md` (locked decision: `XPAY_DOCS_BASE_URL`)

## สภาพแวดล้อมที่รันจริง
| env | details | evidence |
|---|---|---|
| host | macOS arm64, go1.27.5, bun | `go version` → `go1.27.5 darwin/arm64` |
| load | ช่วงรัน load average สูงผิดปกติ (~200+, qemu emulator 90% CPU) | `uptime` → `load averages: 214.44 205.27 151.70` — มีผลกับ coverage run (ดู G1) |

## Success Criteria (ROADMAP Track C, Phase 11)

| # | Success Criterion | Status | Evidence (คำสั่งที่รันจริง + exit) |
|---|---|---|---|
| 1 | Home site shows Thai overview with links to usage docs | ✓ VERIFIED | `frontend/home/src/home.tsx` เพิ่ม `<section className="home-help" id="thai-help">` (nav จาก `guides.filter(section=="คู่มือภาษาไทย")` = 11 รายการ, label = catalog title, href = `guidePath`) + CSS `.home-help` ใน `homepage.css`; vitest `home/src/home.spec.tsx` → **"lists every Thai catalog guide as a relative document link" PASS** (`bun x vitest run home/src/home.spec.tsx` → exit 0, 5 tests) |
| 2 | Console pages show contextual help links (Payments, Providers, Apps, Settings) | ✓ VERIFIED | `XPAY_DOCS_BASE_URL` ใน `internal/config/config.go` (default `http://127.0.0.1:8051`, trailing `/` ถูกตัด, ผิดรูป → startup error) → `Options.DocsBaseURL` → `renderWith` → `view.DocsBaseURL`; `<p class="page-help">` ใน `dash_payments`(th-console)/`dash_providers`(th-providers)/`dash_apps`(th-apps)/`dash_settings`(th-settings); `.page-help` ใน `dash.css`; Go tests `TestPageHelpLinks` + `TestPageHelpDefaultBase` → **PASS** (`go test ./internal/dashboard/ -run TestPageHelp -v` → `ok … 8.565s`, sqlite PASS / postgres SKIP ไม่มี `XPAY_TEST_POSTGRES_URL`) |
| 3 | Link check passes with zero broken links | ✓ VERIFIED | `bun scripts/check-ui-doc-links.ts` (ใหม่, 5 assertions: href shape ไม่ hardcode origin / slug ∈ catalog section ไทย / `docs/th-*.md` มีบนดิสก์ / home hrefs relative / ครบ 4 slug HELP-02) → **exit 0** `Checked 4 UI help links across 4 templates and home TSX: shape, catalog membership, files on disk, all 4 HELP-02 slugs present.`; `check:docs` เดิมยัง exit 0 (`Checked 33 public guides`) |

**Score:** 3/3 success criteria verified

## Requirement IDs (REQUIREMENTS.md v1.1 ↔ plans)

| Requirement | นิยาม | Source | Status | Evidence |
|---|---|---|---|---|
| HELP-01 | Home site shows a Thai overview help section linking to the usage docs | 11-PLAN Task 1 | ✓ CLOSED | `section#thai-help` + nav 11 ลิงก์จาก catalog + CTA `ดูคู่มือภาษาไทยทั้งหมด` → `/docs`; vitest case ยืนยันทุก slug + ไม่มี `http` ใน href |
| HELP-02 | Dashboard shows contextual help links per major page pointing at the Thai docs | 11-PLAN Task 2 | ✓ CLOSED | 4 หน้ามี `page-help` + `TestPageHelpLinks` ยืนยัน `href="http://docs.example:8051/docs/th-*"` ครบ 4 slug + label คงที่; default base = root-relative (`TestPageHelpDefaultBase`) |
| HELP-03 | All UI help links resolve (no broken/404 links; verified by check) | 11-PLAN Task 3 | ✓ CLOSED | `check-ui-doc-links.ts` exit 0 — slug ∈ catalog ⇒ route ลงทะเบียนใน `cmd/xpay-home/main.go` pages map + ไฟล์ `docs/th-*.md` stat ผ่าน = ไม่มีทาง 404 |

**Score:** 3/3 requirement IDs closed

## คำสั่งหลัก + exit (ทุกอันรันจริงในรอบนี้)

| คำสั่ง | exit | ผลสรุป |
|---|---|---|
| `gofmt -l internal/config internal/dashboard pkg/hub/xpay.go` | 0 | ว่าง (ฟอร์แมตสะอาดหลัง `gofmt -w`) |
| `go build ./...` | 0 | ไม่มี error |
| `go vet ./internal/config/ ./internal/dashboard/ ./pkg/hub/` | 0 | ไม่มี finding |
| `go test ./internal/config/ ./docs/ ./cmd/xpay-home/ -count=1` | 0 | `ok` ทุก package (รวม `TestDocsBaseURL` + docs_links_test) |
| `go test ./internal/dashboard/ -count=1` | 0 | `ok … 17.063s` (ก่อนเพิ่ม page_help_test) |
| `go test ./internal/dashboard/ -run TestPageHelp -count=1` | 0 | `ok … 8.565s` — `TestPageHelpLinks` + `TestPageHelpDefaultBase` PASS (postgres SKIP) |
| `bun run --cwd frontend typecheck` | 0 | `tsc --noEmit` ทั้ง 2 project |
| `bun run --cwd frontend check:docs` | 0 | `Checked 33 public guides` |
| `bun run --cwd frontend check:ui-links` | 0 | `Checked 4 UI help links … all 4 HELP-02 slugs present` |
| `bun run --cwd frontend test:frontend` | 0 | **44 files / 439 tests passed** |
| `bun x vitest run home/src/home.spec.tsx` | 0 | 5 tests รวมเคส HELP-01 ใหม่ PASS |
| `bun run --cwd frontend build` | 0 | dashboard + home build สำเร็จ (`✓ built in 1m 8s`) |

## ข้อสังเกต / งานค้างที่สืบไว้

### G1. `coverage:frontend` รันไม่สำเร็จในรอบนี้ (environmental — ไม่ใช่โค้ด)
- ครั้งที่ 1: worker start ล้มหลายไฟล์ + test timeout (`Test Files 16 failed | 28 passed`); ครั้งที่ 2 (retry): เหลือรันได้แค่ `Test Files 2 passed` → coverage 0.32% → threshold 100% FAIL
- สาเหตุ: host load average ~200+ (qemu emulator 90% CPU + background workers) — ตัวเดียวกันนี้ทำให้ `test:frontend` รอบปกติรันผ่าน 439/439 ใน 6.9s แต่ coverage (forks + instrumentation) start worker ไม่ทัน
- ยังไม่บันทึกเป็น gate FAIL ของโค้ด: `scripts/ci.sh s_react` ไม่ได้รัน coverage; **ต้อง re-run เมื่อเครื่องว่าง** แล้วค่อยยืนยัน threshold 100% ของ `home/src`/`dashboard/src`

### G2. ขอบเขตที่จงใจไม่ทำ
- ไม่แตะ `frontend/dashboard/src/shell.tsx` (help อยู่ใน server-rendered content area เท่านั้น — ตามสเปก)
- ไม่ตั้ง `XPAY_DOCS_BASE_URL` ใน `deploy/staging.env` (gitignored, staging ยังไม่ deploy home site — เจ้าของตั้งเองเมื่อ deploy; ค่า default ชี้ local home site 8051)
- ไม่เพิ่ม help rows นอก 4 หน้าแรก (pattern ขยาย เช่น refunds → `th-refunds` ทำได้ภายหลังโดยไม่ต้องแก้ contract)

## Anti-Patterns / สิ่งที่ตรวจแล้วไม่พบปัญหา
- ไม่มี `dangerouslySetInnerHTML` ในโค้ดใหม่
- ไม่มี hardcode origin ใน template (check assertion ที่ 1 กัน regression)
- ไม่มี anchor หลัง `/docs/th-*` (document-level ทั้งหมด)
- ไม่มี secret ในเอกสาร/โค้ดใหม่

## Gaps Summary
- **ปิดได้ 3/3 REQ:** HELP-01, HELP-02, HELP-03
- **งานค้างที่บันทึกตรง ๆ:** G1 coverage re-run เมื่อเครื่องว่าง; G2 การตั้ง env บน staging จริงเมื่อ deploy home site

---

_Verified:_ 2026-12-13 · _Verifier:_ ZCode agent (ตาม owner สั่ง "ปิด milestone ให้ได้") · implementation + verification รันจริงทุกคำสั่งด้านบน
