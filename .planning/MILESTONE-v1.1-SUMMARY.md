# Milestone v1.1 — Track C (Platform Demo & UAT): สรุปผลรวม

- **วันที่เขียน:** 2026-12-12 · **Branch:** `checkpoint/baseline-gitmodules-ci`
- **ขอบเขต:** REQ-IDs 19 ตัวใน `.planning/REQUIREMENTS.md` (ENV-01..03, UAT-01..10, DOC-01..03, HELP-01..03)
- **แหล่งอ้างอิง:** `07-VERIFICATION.md` … `10-VERIFICATION.md` ใน `.planning/phases/`, ผลรัน/ผล verify ของแต่ละ phase (บันทึกโดย orchestrator), และ checks ที่รันเองในรอบนี้ (ด้านท้ายสุด)
- **กฎที่ใช้:** REQ ที่หลักฐานไม่ครบ = "ยังเปิด"; หลักฐานมีแต่มีข้อความจริงที่ผิด 1-2 แถว = "บางส่วน"; ไม่มีการปั้นผล, ไม่มี secret ในเอกสารนี้

## สรุปสถานะ: ปิดแล้ว 13 · บางส่วน 2 · ยังเปิด 4 (รวม 19)

## ตาราง REQ-ID ทั้ง 19 แถว

| REQ-ID | คำอธิบายสั้น | สถานะ | หลักฐาน (ไฟล์ + คำสั่ง) |
|---|---|---|---|
| ENV-01 | Staging URL คงที่เข้าถึงได้ + บันทึกเป็น UAT มาตรฐาน | **ปิดแล้ว** | `.planning/phases/07-uat-framework-staging/07-VERIFICATION.md` SC1 ✓ + `docs/UAT-ENV.md` §1; รันเองรอบนี้: `curl -fsS http://127.0.0.1:18081/healthz` → `{"status":"ok"}` exit 0, `/readyz` → `{"status":"ready"}` exit 0, `lsof` ยืนยัน `paymux 36558` LISTEN 18081 |
| ENV-02 | เจ้าของรัน automated gates (smoke/CI) พร้อมบันทึก command+exit+evidence | **ปิดแล้ว** | `07-VERIFICATION.md` SC2 + `docs/UAT-GATE-RUNS.md` (8 แถว command+exit; FAIL/BLOCKED บันทึกตรง ๆ); verifier Phase 7 re-run `bash scripts/smoke.sh` → exit 0 |
| ENV-03 | Local demo (hub+simulator+payment-tester) บันทึกให้ reproduce ได้ | **ปิดแล้ว** | `07-VERIFICATION.md` SC3 + `docs/UAT-ENV.md` §2 (9 ขั้นตอน, anchor ผ่าน `go test ./docs/`) |
| UAT-01 | Checklist ครบทุกพื้นที่ (ขั้นตอน+ผลที่คาด+คอลัมน์หลักฐาน) | **ปิดแล้ว** | `07-VERIFICATION.md` SC4 + `docs/UAT-CHECKLIST.md` (11 sections, หัวตาราง 4 คอลัมน์ ครบ 12 จุด) |
| UAT-02 | Core money path ผ่านบน staging (ยืนยันด้วย GET ไม่ใช่ return URL) | **ปิดแล้ว** | `.planning/phases/08-core-money-path-uat/08-VERIFICATION.md` SC1 (201 → simulator → GET `status=succeeded`, คำสั่ง+exit ในตารางของไฟล์); verifier Phase 8 อ่าน staging DB ยืนยัน `uUoEOUAZ9Fbomr=succeeded`; **หมายเหตุ:** 41/44 แถวใน checklist ไม่มี exit code ในช่องเดียวกัน (ด้วย gap ด้านล่าง) |
| UAT-03 | Refund สะท้อนบน payment + ledger | **ปิดแล้ว** | `08-VERIFICATION.md` SC2 (201/201/409/409 + trace ledger); verifier ยืนยัน `amount_refunded=49900` + `flags=[refunded_full]` ใน DB |
| UAT-04 | Dashboard walkthrough (setup, sign-in, providers, payments, apps, settings) | **ปิดแล้ว** | `08-VERIFICATION.md` SC3 (ทุกหน้า 200 + กิจกรรมจริง 6 พื้นที่) |
| UAT-05 | Webhook outbound signed ที่ receiver ตรวจผ่าน + inbound ตรวจผ่าน | **ปิดแล้ว** | `08-VERIFICATION.md` SC4 — outbound รันบน local demo ตาม `docs/UAT-ENV.md` §2 (บน staging **BLOCKED** ด้วย SSRF guard บันทึกตรง ๆ), inbound บน staging (`POST /hooks/…` 200 / ลายเซ็นผิด 401) |
| UAT-06 | Merchant เดโมครบวงจรด้วยคู่มือไทยคนเดียว (no agent assistance) | **ยังเปิด** | human_verification — `docs/UAT-CHECKLIST.md:255` (§12) + `08-VERIFICATION.md` SC5: **ยังไม่มี human รันจริง**; นิยาม REQ ห้าม agent รันแทน |
| UAT-07 | SDK/examples ผ่าน (Go/JS SDK, api-client, payment-tester, receivers ×3) | **ปิดแล้ว** | `.planning/phases/09-extended-modules-uat/09-VERIFICATION.md` SC1 (exit 0 ทุกชุด: SDK 1.954s, JS 16 pass, payment-tester 9 pass/0 fail, receivers 3 suites + live inbox 2/2/2); verifier ตรวจจาก `/tmp` logs; **หมายเหตุ:** แถว 1.6/2.1 ไม่มี command+exit ในช่อง |
| UAT-08 | Connectors ทุกตัวมีแถวผ่านหรือแถวข้ามพร้อมเหตุผล | **ปิดแล้ว** | `09-VERIFICATION.md` SC2 (`capmatrix -check` exit 0, `go test ./connectors/...` ok ทั้ง 10 packages, simulator รัน live, 8 เจ้า + remote + promptpay = SKIPPED พร้อมเหตุผลไม่มี sandbox credentials) |
| UAT-09 | Subscriptions/disputes/invoices+credit notes/payouts: create → lifecycle → evidence | **บางส่วน** | `09-VERIFICATION.md` SC3 — 4 พื้นที่รันจริงครบ (verifier ตรวจ live: sub active→canceled, dispute won + ledger, invoice/CN PDF จริง, payout succeeded) **แต่** แถว `docs/UAT-CHECKLIST.md:205` (§11.4 แถว 4.3) อ้าง dispute เป็น `accepted` ทั้งที่จริงเป็น `lost` — ยืนยันเอง: `grep status-lost /tmp/p9-dispute2-accept.html` → `status-lost">lost` และ `09-VERIFICATION.md:26,62` ซ้ำข้อความผิด — **ต้องแก้หลักฐานก่อนปิด** |
| UAT-10 | Admin/platform: OIDC (ถ้า config), MCP endpoints, audit/logs, health/metrics | **บางส่วน** | `09-VERIFICATION.md` SC4 — OIDC = NOT_CONFIGURED มีเหตุผล (`XPAY_OIDC_*`=0 + ไม่มี SSO UI), MCP discovery/401/405 + tests exit 0, healthz/readyz/metrics exit 0 **แต่** (ก) แถว `docs/UAT-CHECKLIST.md:240` (9.1) อ้าง audit มี action `payout` + "26 แถว" — verifier ตรวจ live: ไม่มีแถว payout เลย + data rows = 25; (ข) MCP full OAuth flow (authorize→token→tools/call) ยังไม่รัน (`09-VERIFICATION.md` G3, แถว 8.3 = partial ตรง ๆ) |
| DOC-01 | คู่มือไทยใน `docs/` รายพื้นที่ (steps+expected+troubleshooting) | **ปิดแล้ว** | `.planning/phases/10-thai-usage-docs/10-VERIFICATION.md` SC1; รันเอง: `ls docs/th-*.md \| wc -l` → **11** |
| DOC-02 | Docs index ลิงก์ครบทุกฉบับ | **ปิดแล้ว** | `10-VERIFICATION.md` SC2; รันเอง: `grep -c '"slug": "th-' cmd/xpay-home/docs-catalog.json` → **11**; `bun scripts/check-docs.ts` → exit 0 `Checked 33 public guides` (บันทึกใน 10-VERIFICATION) |
| DOC-03 | ทุกแถว UAT checklist ลิงก์กลับ usage doc ของตัวเอง | **ปิดแล้ว** | `10-VERIFICATION.md` SC3 (แทนครบ 84 แถว + anchor ผ่าน docs_links_test); รันเอง: `go test ./docs/ -count=1` → exit 0 `ok github.com/xpopit/xpay/docs 0.578s` |
| HELP-01 | Home site มี Thai overview help เชื่อมไป usage docs | **ยังเปิด** | Phase 11 **ยังไม่ implement** — `find .planning -name '11-*'` → ว่าง (ไม่มี 11-PLAN/11-VERIFICATION), engineer บันทึก `artifacts: []`, ยังไม่ได้แก้ `frontend/home/src/home.tsx` |
| HELP-02 | Dashboard มี contextual help links รายหน้า | **ยังเปิด** | ยังไม่ได้เพิ่ม; ยังไม่ตัดสินใจกลไก (hub เสิร์ฟเฉพาะ `GET /docs` — `pkg/hub/xpay.go:573-574` ไม่มี `/docs/th-*`, คู่มือไทยอยู่บน home site คนละ origin) |
| HELP-03 | UI help links ทั้งหมด resolve (มี check ยืนยัน) | **ยังเปิด** | ยังไม่มี test ครอบคลุม UI links; gates ของ Phase 11 (`bun run --cwd frontend typecheck`, `test:frontend`) = **not run** |

## Gaps และ human tests ที่เหลือ

### Human tests (ต้องเป็นคนรัน — agent รันแทนไม่ได้)
- **UAT-06 (ยังเปิด):** merchant/ผู้ทดสอบรันเดโมครบวงจรตาม `docs/UAT-GUIDE.md` §user-demo คนเดียว แล้วเติมผลที่แถว §12 ของ `docs/UAT-CHECKLIST.md` (บรรทัด 255, ปัจจุบัน = `human_verification`)

### Gaps ที่บันทึกโดยแต่ละ phase (ยังไม่แก้ — ห้ามแก้โค้ด/สคริปต์เพื่อให้ผ่าน)
- **Outbound webhook บน staging BLOCKED:** SSRF guard บล็อก `127.0.0.1` (`XPAY_ALLOW_PRIVATE_WEBHOOKS` ไม่ได้ตั้ง) — รันบน local demo ตาม `docs/UAT-ENV.md` §2 (กระทบวิธีรันของ UAT-05 แต่ไม่กระทบ REQ)
- **Simulator auto-webhook บน staging ล้ม:** base URL `https://10.252.1.8:18080` (cert self-signed จาก proxy) ไม่ถูก trust → x509 unknown authority — lifecycle เดินด้วยวิธีสำรอง (return-flow fetch, signed webhook จำลอง, reconciliation run)
- **`checkout_url` ชี้ base URL เดิม** (port 18080 = forward ไป container `xpay-platform-api-1`) — เปิด path เดิมบน `http://127.0.0.1:18081` แทน
- **Awkward rows ยังไม่รัน 2 แถว:** `Pending → succeed`, `Late success after expiry` (รันแล้ว 3/5: Fail, Authorize, Cancel)
- **`webhook_retry_schedule` = FAIL/known gap:** `pkg/hub/xpay.go:273` `outbound.New(...)` ไม่ส่ง `RetrySchedule` — รันเอง: `grep -c RetrySchedule pkg/hub/xpay.go` → 0 (exit 1)
- **MCP full OAuth flow ยังไม่รัน** (authorize → token → `tools/call`) — แถว 8.3 = partial ตรง ๆ
- **OIDC = NOT_CONFIGURED** ตามสภาพแวดล้อม (`XPAY_OIDC_*` = 0, ไม่มี SSO UI) — REQ อนุญาตให้ทำเครื่องหมายพร้อมเหตุผล
- **Staging internal port:** `docs/UAT-ENV.md` §1 ระบุ 19100 แต่ instance จริง (paymux PID 36558) ฟังที่ 19101
- **API status หลัง refund เต็ม ยัง `succeeded`** (มี `amount_refunded` + `flags=[refunded_full]` + badge บน dashboard) — บันทึกตามจริง
- **รูปแบบหลักฐาน checklist:** 41/44 แถว §1-10 ไม่มี exit code ในช่องเดียวกัน (ขัดกฎตัวเอง `docs/UAT-CHECKLIST.md:27`); แถว 1.6/2.1 ของ §11 เช่นกัน; ไม่มี raw log ของรอบ Phase 8 (`find .re/round2/logs -newermt 2026-12-11` → 0 ไฟล์ — ตามผล verify)
- **หลักฐานผิดที่ต้องแก้ (ก่อนปิด UAT-09/UAT-10):** แถว 4.3 (`accepted` → จริง `lost`), แถว 9.1 (action `payout` ไม่มีจริง + "26 แถว" → จริง 25 data rows)

## งานค้างที่บันทึกไว้

1. **Staging `compose up --build` ยัง BLOCKED** — สาเหตุ read-only: `deploy/docker/Dockerfile.dockerignore:10-12` มี `docs/*` re-include เพียง `!docs/embed.go` + `!docs/openapi.yaml` (ไม่มี `!docs/i18n` → `docs/embed.go:15 //go:embed i18n` ล้ม), ไม่มี `.dockerignore` ที่ root; และ context `xerp2052` = remote daemon `tcp://10.252.1.2:2375` เข้าไม่ถึงจากเครื่องนี้ (local = orbstack) — **ห้ามแก้ตามข้อกำหนด** รอเจ้าของตัดสินใจ
2. **govulncheck** — Phase 7/8 บันทึก FAIL exit 3 (6 stdlib vulns บน go1.27.4, fixed in 1.27.5) → **ปิดแล้วโดยงานแบ็กล็อก:** commit `8198992d` (go.mod → 1.27.5) + `govulncheck@latest ./...` → exit 0 `No vulnerabilities found` (หลักฐานจากผลแบ็กล็อก); ยืนยันเองรอบนี้: `go version` → `go1.27.5`
3. **แบ็กล็อกที่ข้ามตาม ask:** รายการ 3-4 (บันทึกอาการใน Phase 8 แล้ว — นอกขอบเขต), รายการ 5 (บันทึกใน `xpay-platform` STATE — ไฟล์ต้องห้าม ห้ามแตะ)
4. **ประวัติการแก้ trailer (งาน set0):** (ก) strip trailer ออกจาก 2 commits ด้วย `git commit-tree` + `git reset --soft` (tree เดิมทุก byte — เพราะ HEAD เดิมมีไฟล์ต้องห้าม `.planning/STATE.md`/`ROADMAP.md` วิธี add+commit แบบเดิมจะบังคับแตะมัน): `44d4582a→734d816c`, `b8b629fe→c5ec39b8`, backup branch `backup/pre-trailer-strip`; (ข) `core.hooksPath=.githooks` + hook `commit-msg` บล็อก trailer (ทดสอบบล็อกจริง exit 1); (ค) fix `scripts/ci.sh` s_trailers pipefail false-pass (commit `4e3f3dc7`) — harness 4 cases คืน exit ถูกทั้งสองทาง; **ตรวจปัจจุบัน (รันเอง):** `git log 2edf9a50..HEAD --format=%B | grep -icE '^(co-authored-by|signed-off-by|generated-by):'` → 0 (grep exit 1)
5. **ยังไม่ใช่ความรับผิดชอบของ phase (งาน orchestrator):** `.planning/REQUIREMENTS.md` ยังไม่มี tick เลย (รันเอง: 0 tick / 19 ว่าง) และ `.planning/STATE.md`/`ROADMAP.md` ยังไม่ถูก phases 7-11 อัปเดต (MI-01 จาก 07-VERIFICATION) — ทั้งคู่เป็นไฟล์ที่ subagent ถูกห้ามแตะ

## ผลตรวจสอบอิสระ (verifier แต่ละ phase — จากผลรันของ ask)

- **Phase 8:** ยืนยันสาระครบ (re-run curl/DB/grep) — discrepancy medium: checklist 41/44 แถวไม่มี exit ในช่อง; low: ไม่มี raw log, REQUIREMENTS ยังไม่ tick
- **Phase 9:** discrepancy medium ×2 (แถว 4.3 `accepted`→จริง `lost`; แถว 9.1 action `payout` ไม่มีจริง + 26→25 แถว), low ×2 (แถว 1.6/2.1 รูปแบบ) — ผมยืนยันซ้ำด้วย `/tmp/p9-dispute2-accept.html` (status-lost) และ `sed -n '205p;240p' docs/UAT-CHECKLIST.md`
- **Phase 10:** discrepancy low ×2 (คำอ้าง `grep go:embed` ไม่ตรงตัวอักษร, secret-scan row reproduce ไม่ได้ตามตัวอักษร) — สาระ "ไม่มี markdown ใน embed / ไม่มี secret" ตรวจแทนแล้วผ่าน
- **Phase 11:** ไม่มี discrepancy (ไม่มีอะไรให้ตรวจ — ยังไม่ได้แก้ไฟล์ใด)

## Checks ที่รันเองในรอบนี้ (คำสั่ง + exit + output)

| คำสั่ง | exit | output |
|---|---|---|
| `go test ./docs/ -count=1` | 0 | `ok github.com/xpopit/xpay/docs 0.578s` |
| `git log 2edf9a50..HEAD --format=%B \| grep -icE '^(co-authored-by\|signed-off-by\|generated-by):'` | 1 | `0` |
| `curl -fsS http://127.0.0.1:18081/healthz` + `/readyz` | 0 / 0 | `{"status":"ok"}` / `{"status":"ready"}`; `lsof` → `paymux 36558` LISTEN 18081 |
| `grep -Fc 'ยังไม่รัน (Phase 8)'` / `(Phase 9)` `docs/UAT-CHECKLIST.md` | 1 / 1 | `0` / `0` |
| `ls docs/th-*.md \| wc -l` + `grep -c '"slug": "th-' cmd/xpay-home/docs-catalog.json` | 0 | `11` / `11` |
| `find .planning -name '11-*'` | 0 | ว่าง (ไม่มี artifacts Phase 11) |
| `grep -c RetrySchedule pkg/hub/xpay.go` | 1 | `0` (ยืนยัน gap แถว 10.3) |
| `grep -n 'docs/\*' deploy/docker/Dockerfile.dockerignore` + `!docs/` | 0 | บรรทัด 10-12: `docs/*`, `!docs/embed.go`, `!docs/openapi.yaml` (ไม่มี `!docs/i18n`) |
| `grep status-lost /tmp/p9-dispute2-accept.html` | 0 | `status-lost">lost` (ยืนยัน discrepancy แถว 4.3) |
| `grep -c '^\- \[x\] \*\*\(ENV\|UAT\|DOC\|HELP\)'` / `\[ \]` `.planning/REQUIREMENTS.md` | 1 / 0 | `0` / `19` |
| `git diff --name-only 00067a5a..HEAD` | 0 | `go.mod`, `scripts/ci.sh` เท่านั้น (แบ็กล็อกไม่แตะไฟล์ต้องห้าม) |
| `go version` | 0 | `go1.27.5 darwin/arm64` |
| `git config core.hooksPath` | 0 | `.githooks` |

**ไม่ได้ re-run ในรอบนี้** (รายงานเป็น not run — หลักฐานมาจากไฟล์ verification ของแต่ละ phase): `scripts/smoke.sh`, `govulncheck`, `bun scripts/check-docs.ts`, `bun run --cwd frontend typecheck`/`test:frontend`, SDK/receiver test suites, การยิง staging money-path (curl สร้าง/refund/webhook) — ทุกอันมี command+exit บันทึกใน `07/08/09/10-VERIFICATION.md` และ/หรือถูก verifier อิสระ re-run แล้วตามที่อ้างในตาราง

---
_เขียนโดย subagent ผู้รายงาน-milestone · 2026-12-12 · ไม่มี secret ในเอกสารนี้_
