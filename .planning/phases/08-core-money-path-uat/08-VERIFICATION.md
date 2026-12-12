---
phase: 08-core-money-path-uat
verified: 2026-12-12
status: partial
score: 4/5 success criteria met (SC5 = human_verification); 4/5 requirement IDs closed
overrides_applied: 0
re_verification: false
---

# Phase 8: Core Money Path UAT — Verification Report

**Phase Goal:** พิสูจน์ core money path บน UAT environment: create payment → checkout → simulator → API status, refund, signed webhook delivery, operator console walkthrough (ROADMAP Track C Phase 8)
**Verified:** 2026-12-12 (branch `checkpoint/baseline-gitmodules-ci`)
**Status:** partial — SC1–SC4 มีหลักฐานรันจริงครบ; SC5 (UAT-06) เป็น human_verification ตามนิยาม REQ

## สภาพแวดล้อมที่รันจริง (test mode + connector Simulator เท่านั้น)

| สภาพแวดล้อม | รายละเอียด | หลักฐาน |
|---|---|---|
| Staging URL `http://127.0.0.1:18081` | healthz/readyz → `{"status":"ok"}` / `{"status":"ready"}` exit 0; ผู้ให้บริการจริงคือ host process `paymux serve` PID 36558 (`/Users/xpop/.local/share/xpay-thai-uat/`, เริ่ม Dec 6) — **ไม่ใช่** container ของ compose project `xpay-staging` (`docker compose … ps` ว่างเปล่า, ไม่มี container ฟัง 18081); instance อยู่ในสถานะ first-run ตอนเริ่มรอบ | `curl …/healthz` → exit 0; `lsof -nP -iTCP:18081` → `paymux 36558`; `docker compose --env-file deploy/staging.env -f deploy/docker-compose.staging.yml ps` → ว่าง exit 0 |
| Local demo `http://127.0.0.1:18085` | ตาม docs/UAT-ENV.md §2: `go build -o bin/xpay ./cmd/xpay` → exit 0; รันด้วย SQLite + `XPAY_DEV_SKIP_2FA=true` + `XPAY_ALLOW_PRIVATE_WEBHOOKS=true` (พอร์ต 8080 ถูก `xerp-serv` ยึด ตาม UAT-GUIDE §10 gap 8 จึงใช้ 18085) | build exit 0; `bin/xpay version` → `xpay dev` exit 0; healthz → `{"status":"ok"}` exit 0 |

## Success Criteria (ROADMAP Track C, Phase 8)

| # | Success Criterion | Status | Evidence (คำสั่งที่รันจริง + exit) |
|---|---|---|---|
| 1 | Create payment → checkout → simulator succeed → `GET /v1/payments/{id}` ยืนยันสถานะ | ✓ VERIFIED | `POST /v1/payments` + `Idempotency-Key: p8-money-path-1` → **201** `id=uUoEOUAZ9Fbomr` amount=49900 INR; `GET /pay/uUoEOUAZ9Fbomr?t=…` → **303** → หน้า simulator แสดง `499.00`/`INR`; `POST /sim/… action=succeed` → **303** → `/return/…` → **303** `…thanks?…&status=succeeded`; **ยืนยันด้วย** `GET /v1/payments/uUoEOUAZ9Fbomr` → **200 `status=succeeded`** (ไม่ได้ยืนยันจาก return URL) — ทุกคำสั่ง exit 0 |
| 2 | Refund สะท้อนบน payment พร้อม ledger evidence | ✓ VERIFIED | `POST /v1/payments/uUoEOUAZ9Fbomr/refunds` amount=10000 → **201** `ref_01m9mh4s0xf4rv0t4qvmxcrhqw` (partial) และ amount=39900 → **201** `ref_01m9mh613memctpat8ts6g8kdt`; `GET /v1/refunds/ref_01m9mh613…` → **200 `status=succeeded`**; `GET /v1/payments/uUoEOUAZ9Fbomr` → **200** `amount_refunded=49900` (เต็ม 49900) `flags=[refunded_full]`; over-refund 999999 → **409** `refund_amount_exceeds_balance`; refund ที่ยังไม่ captured → **409** `not_refundable`; trace `GET /dashboard/payments/uUoEOUAZ9Fbomr` → **200** แสดง Refund 100.00 + Refund 399.00 (Succeeded) และ ledger `Amount 499.00 / Provider fee -9.98 / Refunded -499.00` |
| 3 | Console walkthrough (setup, providers, payments, apps, settings) ใช้งานได้จริงไม่มี error | ✓ VERIFIED | first-run `POST /setup` → **200 "Setup complete"**; sign-in `POST /dashboard/login` → **303** `/dashboard/login/totp` → POST TOTP → **303** `/dashboard/`; หน้า `payments`/`apps`/`providers`/`settings`/`settings/routing`/app tabs → **200** ทุกหน้า (มี title ถูกต้อง); เพิ่ม simulator `POST /dashboard/providers` → **303** `pa_01m9mgsxmdfdrtnzcfvk7hayjx`; สร้าง app `POST /dashboard/apps` → **303**; key revoke → **303** แล้วเรียก `/v1` → **401**; settings `payment_ttl` 30→45→30 → **303** ทุกครั้ง ค่ากลับถูกต้อง; ไม่มีหน้าใด error (ทุกการตอบกลับเป็น 2xx/3xx ที่คาด) |
| 4 | Outbound signed webhook โดย receiver example + inbound provider webhook ตรวจผ่าน | ✓ VERIFIED (outbound รันบน local demo — ดูข้อสังเกต G2) | **Outbound:** ลงทะเบียน endpoint → `http://127.0.0.1:9000/` (200) → สร้าง payment → `webhook_deliveries` = `delivered`, `last_status=204`; receiver `examples/webhook-receiver/receiver.py` ตรวจ HMAC-SHA256 (`webhook-id/timestamp/signature` v1) ผ่านและบันทึก inbox `evt_01m9mhwmphfwns4yg4jtznrmcz → payment.created` + `evt_01m9mj0s4tem3rxk9zezwgdaxw → payment.succeeded`; **replay:** POST envelope เดิม 2 ครั้ง → 204 ทั้งคู่ inbox count=1, tampered → 400, hub Redeliver → attempts=2 แต่ inbox ยัง 1; **Inbound:** `POST /hooks/pa_01m9mgsxmdfdrtnzcfvk7hayjx` ลายเซ็น `X-Simulator-Signature` ถูกต้อง → **200** แล้ว `GET /v1/payments/CZfvajZC8bfoLp` ก่อน=created → หลัง=**succeeded**; ลายเซ็นผิด → **401 "invalid signature"** + payment `UFEXQsGGc4DzZQ` ยัง created attempts=0 |
| 5 | Merchant เดโมครบวงจรด้วยคู่มือไทยคนเดียว ไม่มี agent ช่วย | ⚠ human_verification | นิยาม REQ (REQUIREMENTS.md UAT-06: "no agent assistance") กันไม่ให้ agent รันแทน — บันทึกเป็นแถว `human_verification` ใน docs/UAT-CHECKLIST.md §12 พร้อมเหตุผล; **ยังไม่มี human รันจริงในรอบนี้** |

**Score:** 4/5 success criteria verified (SC5 = human_verification, ไม่นับผ่าน)

## Requirement IDs (REQUIREMENTS.md v1.1 ↔ plans)

| Requirement | นิยาม | Source | Status | Evidence |
|---|---|---|---|---|
| UAT-02 | Core money path ผ่านบน staging: create → checkout → simulator succeed → ยืนยันด้วย GET (ไม่ใช่ return URL) | 08-PLAN Task 2 | ✓ CLOSED | ดู SC1 — ทุกขั้นรันบน `127.0.0.1:18081` ด้วยคำสั่งจริง exit 0; แถวพื้นที่ 4-5 ใน UAT-CHECKLIST เต็มแล้ว (`grep -Fc 'ยังไม่รัน (Phase 8)'` = 0) |
| UAT-03 | Refund: สร้าง refund → ยอดสะท้อนบน payment + ledger | 08-PLAN Task 3 | ✓ CLOSED | ดู SC2 — partial/full/over/uncaptured ครบ 4 กรณี + trace ledger; หมายเหตุตามจริง: หลัง refund เต็ม API `status` ยังเป็น `succeeded` (มี `amount_refunded=49900` + `flags=[refunded_full]` + dashboard badge "refunded") — บันทึกในช่องหลักฐานแถว 7.1 |
| UAT-04 | Dashboard walkthrough: setup, sign-in, providers, payments, apps, settings ใช้ได้ | 08-PLAN Task 5 | ✓ CLOSED | ดู SC3 — ทุกหน้า 200 + กิจกรรมจริงครบ 6 พื้นที่; แถวพื้นที่ 1/3/8/9/10 เต็มแล้ว |
| UAT-05 | Webhook: outbound signed ที่ receiver example ตรวจผ่าน + inbound ตรวจผ่าน | 08-PLAN Task 4 | ✓ CLOSED (outbound บน local demo — UAT-ENV §2) | ดู SC4 — outbound บน staging URL **BLOCKED** (`webhook target resolves to a private address (127.0.0.1)` — ไม่มี `XPAY_ALLOW_PRIVATE_WEBHOOKS`) จึงรันบน local demo ตามวิธีที่ UAT-ENV อนุญาต; inbound รันบน staging URL |
| UAT-06 | Merchant เดโมด้วยคู่มือไทยคนเดียว | 08-PLAN Task 6 | ✗ NOT CLOSED — human_verification | ต้องให้คนรันเอง; แถว §12 ของ UAT-CHECKLIST บันทึกไว้พร้อมเหตุผล |

**Score:** 4/5 requirement IDs closed, 1 human_verification (ไม่ปั้นผล)

## คำสั่งหลัก + exit (ทุกอันรันจริงในรอบนี้)

| คำสั่ง | exit | ผลสรุป |
|---|---|---|
| `curl -fsS http://127.0.0.1:18081/healthz` / `/readyz` | 0 / 0 | `{"status":"ok"}` / `{"status":"ready"}` |
| `docker compose --env-file deploy/staging.env -f deploy/docker-compose.staging.yml ps` | 0 | ไม่มี container (ว่างเปล่า) |
| `docker context ls` + `docker --context xerp2052 info` | 0 / ต่อ daemon ล้ม | context `xerp2052` = `tcp://10.252.1.2:2375` → `Cannot connect to the Docker daemon` — เป็น remote daemon (ไม่ใช่ local); ในรอบนี้ `DOCKER_HOST` = unset, active context = `orbstack` |
| `go build -o bin/xpay ./cmd/xpay` | 0 | binary 78,171,106 B |
| `./bin/xpay version` | 0 | `xpay dev` |
| `POST /setup` (staging) → 200 "Setup complete - Paymux"; local demo → 200 "Setup complete - xPay" | 0 (curl) | first-run ผ่านทั้งสอง environment |
| `POST /dashboard/login` + `POST /dashboard/login/totp` (TOTP จาก secret ตอน setup) | 0 (curl) | 303 → 303 `/dashboard/` |
| `POST /v1/payments` + Idempotency-Key | 0 (curl) | **201** id=`uUoEOUAZ9Fbomr` |
| `GET /v1/payments/uUoEOUAZ9Fbomr` หลัง succeed | 0 (curl) | **200** `status=succeeded` |
| `POST …/refunds` 10000 / 39900 / 999999 / บน payment ไม่ captured | 0 (curl) | **201 / 201 / 409 / 409** |
| `GET /v1/refunds/ref_01m9mh613memctpat8ts6g8kdt` | 0 (curl) | **200** `status=succeeded` |
| `POST /hooks/pa_…` ลายเซ็นถูก / ลายเซ็นผิด | 0 (curl) | **200** / **401** |
| receiver `python3 examples/webhook-receiver/receiver.py` + delivery จาก hub | 0 (process) | inbox rows: `payment.created`, `payment.succeeded` (ตรวจลายเซ็นผ่าน) |
| `POST` envelope เดิม 2 ครั้ง → receiver / tampered | 0 (curl) | **204, 204** inbox=1 / **400** |
| `POST …/webhooks/replay` (hub Redeliver) | 0 (curl) | attempts=2 แต่ inbox ยัง 1 |
| `POST /dashboard/settings/routing` (rule pin / reject / fallback / restore) | 0 (curl) | 303 ทุกครั้ง; `POST /v1/payments` ตอน reject → **422** `currency_not_accepted` + count 7→7 |
| `POST /v1/payments` ด้วย key `payments:read` | 0 (curl) | **403** `insufficient_scope` |
| `POST …/keys/…/revoke` แล้วเรียก `/v1` | 0 (curl) | **401** `invalid API key` (active key → 200) |
| `go run ./scripts/capmatrix -check` | 0 | matrix ตรงกับ connector declarations |
| `go build ./docs/` | 0 | `//go:embed i18n` ผ่านใน tree ปัจจุบัน |
| `go test ./docs/ -count=1` | 0 | `ok github.com/xpopit/xpay/docs` (link/anchor test) |
| playwright viewport 360×740 เปิดหน้า simulator | 0 (evaluate) | `scrollWidth=360=clientWidth`, `horizontalOverflow=false`, ไม่มี element ล้นจอ |
| `grep -Fc 'ยังไม่รัน (Phase 8)' docs/UAT-CHECKLIST.md` | 1 (ไม่พบ) | = 0 — แถวพื้นที่ 1-10 เต็มหมด |
| `grep -En 'pmx_(test\|live)_(sk\|pk)_[A-Za-z0-9]{8}\|whsec_…\|XPAY_MASTER_KEY=…\|setup_code pattern' docs/UAT-CHECKLIST.md` | 1 (ไม่พบ) | 0 matches — ไม่มี secret ในเอกสาร |

## ข้อสังเกต / งานค้างที่สืบไว้ (read-only — ไม่ได้แก้เพื่อให้ผ่าน)

### G1. staging `compose up --build` ยัง BLOCKED — สืบแล้วพบสาเหตุ (ไม่แก้)
- **สาเหตุ build context ไม่เห็น `docs/i18n/`:** `deploy/docker/Dockerfile.dockerignore` (กฎต่อ Dockerfile ตามที่ `deploy/docker/Dockerfile:4` ระบุ) มีบรรทัด `docs/*` พร้อม re-include เพียง `!docs/embed.go` และ `!docs/openapi.yaml` — **ไม่มี `!docs/i18n`** จึงถูกกันออกจาก context → `docs/embed.go:15` `//go:embed i18n` ล้มใน build (`pattern i18n: no matching files found`)
- **ข้อเท็จจริงเสริม:** ไม่มี `.dockerignore` ที่ repo root (`ls` → No such file); `docs/i18n/*` เป็นไฟล์ tracked (`git ls-files docs/i18n/` → 6 ไฟล์); `go build ./docs/` ใน tree ปัจจุบัน → exit 0 — แปลว่าปัญหาอยู่ที่ ignore file เท่านั้น
- **DOCKER_HOST:** บันทึก Phase 7 (UAT-GATE-RUNS ENV-02-0) คือ `tcp://10.252.1.2:2375` = context **`xerp2052` = remote daemon** (probe ของรอบนี้: `Cannot connect`); local daemon = `orbstack` (active, `DOCKER_HOST` unset ในรอบนี้); **ห้ามแก้ Dockerfile.dockerignore/สคริปต์เพื่อให้ build ผ่าน** — บันทึกเป็นงานค้างให้เจ้าของตัดสินใจ

### G2. outbound webhook บน staging URL BLOCKED
- `webhook_deliveries.last_error` = `webhook target resolves to a private address (127.0.0.1)` — SSRF guard (`internal/outbound/ssrf.go:25`) บล็อก loopback เว้นแต่ `XPAY_ALLOW_PRIVATE_WEBHOOKS=true` ซึ่ง instance `paymux` ไม่ได้ตั้ง — รัน outbound บน local demo แทน (UAT-ENV §2 กำหนด flag นี้เอง)

### G3. simulator webhook อัตโนมัติบน staging ล้ม (TLS/base URL)
- log: `simulator: sending a webhook … Post "https://10.252.1.8:18080/hooks/pa_…" : tls: failed to verify certificate: x509: certificate signed by unknown authority` — `XPAY_BASE_URL` ของ instance ชี้ `https://10.252.1.8:18080` (self-signed cert จาก `proxy.cjs` ที่รันอยู่จริง PID 28381) แต่ hub ไม่ trust cert นั้น → inbound อัตโนมัติไม่ถึง; การ settle จึงผ่าน `/return/` fetch และ manual signed webhook (แถว 6.3) — **ไม่ได้แก้ config/โค้ด**

### G4. checkout_url ชี้ base URL เดิม
- `checkout_url` = `https://10.252.1.8:18080/pay/…` (port 18080 = OrbStack forward ไป container `xpay-platform-api-1` ไม่ใช่ hub ตัวนี้) — เปิดผ่าน path เดิมบน `http://127.0.0.1:18081` แทน (303 → sim หน้าเดียวกัน) — บันทึกในช่องหลักฐานแถว 4.1

### G5. govulncheck ที่ go1.27.4 (6 stdlib vulns)
- บันทึกจริงใน `docs/UAT-GATE-RUNS.md` ENV-02-4/4b (FAIL exit 3, `GO-2026-7052/7038/7037 …` fixed in go1.27.5) จาก Phase 7 — **รอบนี้ไม่ได้ re-run** (network-heavy; `go version` รอบนี้ = `go1.27.4` exit 0 ตรงบันทึก) — ยังเป็นค้างเหมือนเดิม ห้ามแก้ toolchain ในรอบนี้

### G6. แถว/เคสยังไม่ได้รัน
- awkward cases 2 แถวจากตาราง quickstart §9 ยังไม่ลอง: `Pending → succeed`, `Late success after expiry` (รันแล้ว 3 แถว: Fail, Authorize only, Cancel — ผลตรงตาราง)
- `webhook_retry_schedule` (แถว 10.3) = **FAIL/known gap**: `pkg/hub/xpay.go:273` `outbound.New(...)` ไม่ส่ง `RetrySchedule` (ตรง UAT-GUIDE §10.1) — ไม่มีหลักฐานว่าตั้งค่ามีผลจริง

## Anti-Patterns / สิ่งที่ตรวจแล้วไม่พบปัญหา
- ไม่มี `](http` outbound link ใน UAT-CHECKLIST.md (grep → 0)
- ไม่มี secret ในเอกสารที่แก้ (grep pattern 4 กลุ่ม → 0 matches exit 1)
- ไม่มี AI trailer ใน commit (`docs(08): …` ไม่มี Co-authored-by/Signed-off-by/Generated-by)
- ไฟล์ต้องห้าม (`pkg/hub/looseperms_test.go`, `paymux-thai/**`, `xpay-platform/**`, `.planning/STATE.md`, `.planning/ROADMAP.md`) ไม่ถูกแตะ — git diff จำกัดเฉพาะ `docs/UAT-CHECKLIST.md` + `.planning/phases/08-*`

## Human Verification Required
1. **UAT-06 (SC5):** merchant รันเดโมตามคู่มือไทยคนเดียว — ต้องเป็นคนจริงรัน แล้วเติมผลที่แถว §12 ของ docs/UAT-CHECKLIST.md

## Gaps Summary
- **ปิดได้ 4/5 REQ:** UAT-02, UAT-03, UAT-04, UAT-05 (มีหลักฐาน command+exit+output ครบ; UAT-05 outbound รันบน local demo ตามวิธีที่ UAT-ENV อนุญาต พร้อมบันทึก BLOCKED บน staging URL)
- **ยังไม่ปิด:** UAT-06 = human_verification (นิยาม REQ ห้าม agent รันแทน)
- **งานค้างที่บันทึกตรง ๆ:** compose `--build` BLOCKED (สาเหตุ = `Dockerfile.dockerignore` `docs/*` ไม่เปิด `docs/i18n`; DOCKER_HOST ชี้ remote daemon `xerp2052` ที่เข้าไม่ถึง), outbound บน staging บล็อก private address, simulator auto-webhook ล้ม TLS (base URL), API status หลัง refund เต็มยัง `succeeded`, govulncheck go1.27.4 (ตามบันทึก Phase 7 — ไม่ re-run), awkward rows ที่เหลือ 2 แถว

---

_Verified: 2026-12-12_
_Verifier: UAT engineer subagent (gsd-plan-phase → filesystem-fallback plan; STATE/ROADMAP edits skipped ตามข้อห้ามของงาน — orchestrator ต้องอัปเดตเอง)_
