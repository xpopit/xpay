---
phase: 09-extended-modules-uat
verified: 2026-12-12
status: passed
score: 4/4 success criteria met; 4/4 requirement IDs closed (มีงานค้างที่บันทึกตรง ๆ ใน Gaps)
overrides_applied: 0
re_verification: false
---
# Phase 9: Extended Modules UAT — Verification Report
**Phase Goal:** ครอบคลุม SDK/examples, connectors, billing modules (subscriptions, disputes, invoices, payouts) และ admin surfaces (OIDC, MCP, audit) ด้วย checklist รายพื้นที่ (ROADMAP Track C Phase 9)
**Verified:** 2026-12-12 (branch `checkpoint/baseline-gitmodules-ci`)
**Status:** passed — SC1–SC4 มีหลักฐานรันจริงครบ; งานค้าง/ข้อสังเกตทั้งหมดบันทึกใน Gaps โดยไม่ปั้นผล

## สภาพแวดล้อมที่รันจริง (test mode + connector Simulator เท่านั้น)
| สภาพแวดล้อม | รายละเอียด | หลักฐาน |
|---|---|---|
| Staging URL `http://127.0.0.1:18081` | host process `paymux serve` PID 36558 (`/Users/xpop/.local/share/xpay-thai-uat/`); internal metrics ฟังจริงที่ **127.0.0.1:19101** (ต่างจากตัวเลข 19100 ในตาราง UAT-ENV §1 — 19100 คืออีก instance `./bin/xpay` PID 95988); session ของ Phase 8 ยังใช้ได้ (`GET /dashboard/overview` → 200 `uat-phase8-admin@example.com (admin)`) | `curl …/healthz` → exit 0; `lsof` + `curl …/19101/metrics` → exit 0 |
| Local demo `http://127.0.0.1:18085` | รันเองตาม docs/UAT-ENV.md §2: `go build -o bin/xpay ./cmd/xpay` → exit 0 (78,171,110 B), env `XPAY_LISTEN=127.0.0.1:18085` + `XPAY_ALLOW_PRIVATE_WEBHOOKS=true` + `XPAY_DEV_SKIP_2FA=true`, data `/tmp/p9-demo` — ใช้สำหรับ receiver live ทั้ง 3 ตัว แล้วหยุดหลังจบ (TaskStop exit) | build exit 0; healthz → `{"status":"ok"}` exit 0; first-run setup → 200 "Setup complete" |
| payment-tester worktree `/Volumes/M2_1TB/xdev/xPay-payment-tester` | `bash uat/run.sh` build hub ทิ้งได้เอง + scenario ครบชุด | EXIT=0 (9 pass, 0 fail) |

## Success Criteria (ROADMAP Track C, Phase 9)
| # | Success Criterion | Status | Evidence (คำสั่งที่รันจริง + exit) |
|---|---|---|---|
| 1 | SDK/examples checklists pass (Go SDK, JS SDK, api-client, payment-tester, webhook receivers) | ✓ VERIFIED | **Go SDK** `cd sdk/go && go vet ./... && go test -count=1 -race ./...` → **exit 0** `ok … 1.954s`; **JS SDK** `bun install --cwd sdk/js --frozen-lockfile && bun run --cwd sdk/js typecheck && bun run --cwd sdk/js test && bun run --cwd sdk/js build` → **exit 0** (`16 pass / 0 fail`, build ออก 3 bundles); **api-client** `go test -count=1 ./examples/api-client/...` → **exit 0** + รันจริง `XPAY_URL=http://127.0.0.1:18081 … go run ./examples/api-client` → **exit 0** `Created payment: cExAw5vboLR3b3`; **payment-tester** `bash uat/run.sh` → **EXIT=0** `(9 pass, 0 fail)`; **receivers** 3 test suites → **PY_EXIT=0 / NODE_EXIT=0 / GO_EXIT=0** + รับ signed delivery จริงบน local demo ทีละตัว → inbox **2 events ทุกตัว** (`payment.created` + `payment.succeeded`) |
| 2 | Every connector has a passing row or an explicitly-reasoned skipped row | ✓ VERIFIED | `go run ./scripts/capmatrix -check` → **exit 0**; `go test -count=1 ./connectors/...` → **exit 0** ทุก package (`ok` ทั้ง 10 — simulator 4.440s รวมอยู่); **simulator รัน live จริง** (payment `iAAVWTZWoYcwKt` attempt=simulator → captured/succeeded, payout → succeeded, dispute simulate → won; เคส accept → lost — แก้หลักฐาน 2026-12-13); **8 ผู้ให้บริการจริง + remote + promptpay = SKIPPED (live) พร้อมเหตุผล** ในตาราง UAT-CHECKLIST §11.2: ไม่มี sandbox credentials (หน้า providers มี account เดียวคือ simulator + นับ key `STRIPE_/RAZORPAY_/…` ใน env process staging = 0) |
| 3 | Subscriptions, disputes, invoices/credit notes, payouts checklists pass | ✓ VERIFIED | **Subscriptions** `POST /v1/subscriptions` → **201** incomplete → checkout/sim → `GET` → **active** → `simulate-renewal` + `POST /dashboard/reconciliation/run` → **200** → `renewals_done=2` + renewal payments succeeded + invoices 2 ใบ → `POST …/cancel` → **200 `status=canceled`**; **Disputes** simulate → **200** → signed webhook → **200** (bad sig → **401**) → evidence → **under_review** → won-webhook → **won** + ledger `Dispute hold -777.00 / release 777.00`; เคส 2 accept → **lost** (simulator ยอมความ `connectors/simulator/disputes.go:137`; แก้หลักฐาน 2026-12-13 — เดิมเขียนผิดว่า `accepted`); **Invoices** tax entity + issue_invoices → **200** → invoice `inv_01m9mps2tcfera3whq4vwwzmvb` + `GET /pdf` → **200 application/pdf 27,349 B**; **Credit note** → **200** `crn_01m9mqvyf3ev6tcqygrj8qf4gx` + list → **200** (link invoice+dispute) + PDF → **200 27,585 B**; **Payouts** `POST /v1/payouts` → **201 pending** → **succeeded** ใน 2s + scope test `GET /v1/payments` → **403** |
| 4 | OIDC/MCP/audit rows pass or are marked not-configured with reason | ✓ VERIFIED | **OIDC = NOT_CONFIGURED + เหตุผล**: นับ `XPAY_OIDC_*` ใน env process staging → **0**, login page grep SSO → **0** (ตาม loadOIDC ถ้า issuer ว่าง = ปิด); **MCP** `GET /.well-known/oauth-protected-resource/mcp` → **200** (metadata ครบ), `POST /mcp` ไม่มี token → **401 `invalid_token`**, `GET /mcp` → **405**, `go test -count=1 ./internal/dashboard/ -run MCP` → **exit 0**; **full OAuth flow รันจริงบน staging ครบ (2026-12-13, `/tmp/xpay-mcp-oauth/run_flow.py` EXIT=0): register 201 → consent 303 (PKCE) → token 200 → `initialize`/`tools/list` (20 tools)/`tools/call list_payments` `isError:false` → refresh 200**; **audit/logs** `GET /dashboard/audit` → **200** 25 data rows มี actions จริงรอบนี้ (ไม่มีแถว `payout`; "26" เดิมนับรวม header — แก้หลักฐาน 2026-12-13), `GET /dashboard/logs` → **200**, `/dashboard/logs.jsonl` → **200** 69 entries; **health/metrics** healthz/readyz → **exit 0** ทั้งคู่, `curl …/19101/metrics` → **exit 0** `paymux_build_info{version="dev",db="sqlite"} 1` |

**Score:** 4/4 success criteria verified

## Requirement IDs (REQUIREMENTS.md v1.1 ↔ plans)
| Requirement | นิยาม | Source | Status | Evidence |
|---|---|---|---|---|
| UAT-07 | SDK/examples checklists pass: Go SDK, JS SDK, api-client, payment-tester, webhook receivers (Go/JS/Python) | 09-PLAN Task 1 | ✓ CLOSED | ดู SC1 — ทุกตัวมีคำสั่งจริง+exit จริงใน UAT-CHECKLIST §11.1 (แถว 1.1–1.6); แถว `ยังไม่รัน (Phase 9)` เหลือ **0** (`grep -Fc` → exit 1) |
| UAT-08 | Connectors checklists ผ่านทุกตัว: simulator เสมอ; sandbox/test mode ตามที่มี; แถวข้ามพร้อมเหตุผล | 09-PLAN Task 2 | ✓ CLOSED | ดู SC2 — ตาราง §11.2 มีครบ 11 แถว (matrix 8 + remote + simulator + promptpay): simulator PASS live, ที่เหลือ SKIPPED (live) + PASS (tests) + เหตุผล credential ระบุในแถว |
| UAT-09 | Subscriptions, disputes, invoices/credit notes, payouts: create → lifecycle event → evidence | 09-PLAN Task 3 | ✓ CLOSED | ดู SC3 — ทั้ง 4 พื้นที่มี lifecycle จริง: active/canceled (sub), under_review→won / accept→lost (dispute + ledger), issued→PDF (invoice), issued→PDF (credit note), pending→succeeded (payout) — §11.3–11.6 |
| UAT-10 | Admin/platform: OIDC (ถ้า configured), MCP endpoints, audit/log views, health/metrics | 09-PLAN Task 4 | ✓ CLOSED | ดู SC4 — OIDC ตรวจแล้วไม่ configured (เหตุผล+หลักฐาน env/UI), MCP endpoints รันจริง (discovery/401/405 + tests), audit+logs หน้าจริง, healthz/readyz/metrics exit 0 — §11.7–11.10; **full MCP OAuth flow รันครบแล้ว 2026-12-13 (G3 ปิด)** |

**Score:** 4/4 requirement IDs closed (ไม่มี REQ ที่ปั้นผล)

## คำสั่งหลัก + exit (ทุกอันรันจริงในรอบนี้)
| คำสั่ง | exit | ผลสรุป |
|---|---|---|
| `cd sdk/go && go vet ./... && go test -count=1 -race ./...` | 0 | `ok github.com/xpopit/xpay/sdk/go 1.954s` |
| `bun install --cwd sdk/js --frozen-lockfile && bun run --cwd sdk/js typecheck && bun run --cwd sdk/js test && bun run --cwd sdk/js build` | 0 | tsc ผ่าน + `16 pass 0 fail` + build 3 bundles |
| `go test -count=1 ./examples/api-client/...` | 0 | `ok … 2.487s` |
| `XPAY_URL=http://127.0.0.1:18081 XPAY_API_KEY=… XPAY_IDEMPOTENCY_KEY=p9-apiclient-… go run ./examples/api-client` | 0 | `Created payment: cExAw5vboLR3b3` |
| `cd examples/payment-tester && bash uat/run.sh` (worktree) | 0 | `results written to uat/results.json (9 pass, 0 fail)` |
| `python3 -m unittest discover -s examples/webhook-receiver -p 'test_*.py'` | 0 | `Ran 4 tests … OK` |
| `node --test examples/webhook-receiver-js/receiver.test.mjs` | 0 | `4 pass 0 fail` |
| `go test -count=1 ./examples/webhook-receiver-go/...` | 0 | `ok … 0.521s` |
| receiver live ×3 (Python/Go/JS บน :9000 + local demo) | 0 (แต่ละตัว) | inbox = **2 / 2 / 2** events (created+succeeded) |
| `go run ./scripts/capmatrix -check` | 0 | matrix ตรงกับที่ declare |
| `go test -count=1 ./connectors/...` | 0 | `ok` ทั้ง 10 packages |
| `go test -count=1 ./examples/remote-connector` | 0 | `ok … 0.535s` |
| `POST /v1/subscriptions` (allowed_connectors=simulator) | 0 (HTTP 201) | `sub_01m9mq6ym4fwhave2x5bht24fy` incomplete → checkout → `GET` **active** |
| `POST /dashboard/reconciliation/run` | 0 (HTTP 200) | `renewals_done` 0→2 + renewal payments succeeded + invoices 2 ใบ |
| `POST /v1/subscriptions/{id}/cancel` | 0 (HTTP 200) | `status=canceled` + `canceled_at` |
| `POST /dashboard/payments/{id}/simulate-dispute` | 0 (HTTP 200) | `sim_dsp_684fb138725e3b1d` ใน audit |
| `POST /hooks/pa_…` dispute.created / dispute.won (ลายเซ็น HMAC ถูก) | 0 (HTTP 200) | dispute → `needs_response` → … → **won** |
| `POST /hooks/pa_…` signature=deadbeef | 0 (HTTP 401) | `invalid signature` (negative test) |
| `POST /dashboard/disputes/{id}/evidence` / `/accept` / `/credit-note` | 0 (HTTP 200 ทุกอัน) | `under_review` / `lost` (simulator concede — แก้ 2026-12-13) / `crn_01m9mqvyf3ev6tcqygrj8qf4gx` |
| `GET /v1/invoices?payment_id=…` + `/pdf` | 0 (HTTP 200) | `inv_01m9mps2tcfera3whq4vwwzmvb` + PDF 27,349 B |
| `GET /v1/credit_notes?payment_id=…` + `/pdf` | 0 (HTTP 200) | CN linked invoice+dispute + PDF 27,585 B |
| `POST /v1/payouts` + `GET /v1/payouts/{id}` | 0 (HTTP 201 → 200) | `po_01m9mqxj85ewk8ngqgsn5h7b8z` pending → **succeeded** |
| `GET /v1/payments` ด้วย payout-only key | 0 (HTTP 403) | `insufficient_scope` |
| `ps eww <pid> \| tr ' ' '\n' \| grep -c '^XPAY_OIDC_'` | 0 (ผลนับ = **0**) | ไม่มี OIDC config ใน process staging |
| `curl -fsS …/dashboard/login` + grep SSO | 0 (HTTP 200, match=**0**) | ไม่มีปุ่ม SSO |
| `go test -count=1 ./internal/oidc/` | 0 | `ok … 1.419s` |
| `GET /.well-known/oauth-protected-resource/mcp` | 0 (HTTP 200) | discovery JSON ครบ |
| `POST /mcp` (no token) / `GET /mcp` | 0 (HTTP **401** / **405**) | `{"error":"invalid_token"}` / method not allowed |
| `go test -count=1 ./internal/dashboard/ -run MCP` | 0 | `ok … 1.344s` (postgres SKIP ไม่มี `XPAY_TEST_POSTGRES_URL`) |
| `python3 -I /tmp/xpay-mcp-oauth/run_flow.py` (MCP full OAuth บน staging) | 0 | 8 ขั้นครบ: 401+resource_metadata → discovery 200 → register 201 → login+TOTP 200 → consent 303 (PKCE code) → token 200 → initialize/tools/list(20)/tools/call `isError:false` → refresh 200 — `RESULT: PASS — full OAuth flow complete` |
| `curl -fsS http://127.0.0.1:18081/healthz` / `/readyz` | 0 / 0 | `{"status":"ok"}` / `{"status":"ready"}` |
| `curl -fsS http://127.0.0.1:19101/metrics` | 0 | `paymux_build_info{version="dev",db="sqlite"} 1` |
| `GET /dashboard/audit` / `/dashboard/logs` / `/dashboard/logs.jsonl` | 0 (HTTP 200 ×3) | 25 audit data rows (ไม่มี `payout`; "26" เดิมรวม header — แก้ 2026-12-13) / logs หน้า / 69 entries (warn 52, error 17) |
| `go test -count=1 ./docs/` (หลังแก้ checklist) | 0 | `ok github.com/xpopit/xpay/docs 0.186s` (link anchors ถูกต้อง) |

## ข้อสังเกต / งานค้างที่สืบไว้ (read-only — ไม่ได้แก้เพื่อให้ผ่าน)
### G1. simulator auto-webhook บน staging ล้ม (transport) — บันทึกตามจริง
- หลักฐานรอบนี้: `GET /dashboard/logs.jsonl` มี `provider call failed: POST 10.252.1.8:18080/hooks/pa_01m9mgsxmdfdrtnzcfvk7hayjx -> transport` ซ้ำหลายเวลา (รวม15:42:16 ตรงกับ action=succeed ของ `iAAVWTZWoYcwKt`) — สาเหตุ: base URL ของ instance ชี้ `https://10.252.1.8:18080` (cert self-signed) ตรง G3 ของ Phase 8
- วิธีที่ใช้อุดในรอบนี้ (ไม่แตะโค้ด): **payment** → ตาม `/return/…` ให้จบ (fetch ของ return flow เอง); **dispute** → ส่ง webhook จำลองที่ลงชื่อด้วย HMAC (`<ts>.<body>`, key = ค่าที่บัญชีใช้จริง — ยืนยันด้วยการ reproduce ลายเซ็นของ Phase 8 จาก `/tmp/p8-inbound.env` ก่อน) → 200; **renewal** → `POST /dashboard/reconciliation/run` link เข้า subscription; **payout** → job ใช้ผลจากการเรียก connector ตรง ๆ จึงไม่ต้องรอ webhook
- ยังเป็น gap จริง: ถ้าไม่มี operator/action ดังกล่าว renewal/dispute บน staging จะไม่ converge เอง — เจ้าของควรแก้ base URL/cert ของ instance นี้ (นอกขอบเขตแผนนี้ — ห้ามแก้โค้ด/สคริปต์เพื่อให้ gate ผ่าน)

### G2. OIDC = not-configured (ตามที่ REQ อนุญาต)
- `XPAY_OIDC_*` = 0 keys ใน env process staging + ไม่มี SSO UI — ไม่มี sign-in flow ให้รัน; `go test ./internal/oidc/` exit 0 เป็นหลักฐานว่าโค้ดชุดนี้ผ่าน tests แต่ **ไม่ใช่** การรัน sign-in จริง (ไม่นับเป็นการรัน OIDC)

### G3. MCP full OAuth flow — **ปิดแล้ว (2026-12-13: รันครบบน staging, EXIT=0)**
- รันจริงแล้ว: discovery, 401 unauthenticated, 405 method, automated tests exit 0
- **2026-12-13 เพิ่ม:** full flow 8 ขั้นบน `http://127.0.0.1:18081` ด้วย `/tmp/xpay-mcp-oauth/run_flow.py` (python3 -I, **EXIT=0**): `POST /mcp` ไม่มี token → **401** + `WWW-Authenticate: resource_metadata=` → discovery ทั้ง 2 ใบ **200** (`resource` = `https://10.252.1.8:18080/mcp` ตรง issuer ของ proxy) → `POST /oauth/register` **201** (public client, `token_endpoint_auth_method:none`) → login + TOTP **200** (session) → `GET/POST /dashboard/oauth/authorize` **303** + `code` (PKCE S256, `scopes=payments mode=live apps=all`) → `POST /oauth/token` **200** (access+refresh) → `POST /mcp` `initialize` **200** (`result`), `tools/list` **200** (20 tools รวม `list_payments`/`approve_payment`), `tools/call list_payments` **200** `isError:false` → refresh grant **200** (token ใหม่)
- หมายเหตุ: `list_payments` คืน `payments:[]` (scope/mode filter ของรอบนี้) — ผลลัพธ์เป็น data ไม่ใช่ error; หลักฐาน raw ใน `/tmp/xpay-mcp-oauth/evidence/` (ไม่มี token material — เก็บแค่ความยาว/ข้อความ metadata)

### G4. การเปลี่ยน state บน staging ที่ทำในรอบนี้ (บันทึกตรง ๆ)
- **คืนแล้ว:** routing rule INR → `razorpay, zoho, payu` (เท่าจุดจบ Phase 8 — ยืนยันด้วย GET หลัง restore → value เดิม)
- **คงไว้ (เพิ่มความสามารถสำหรับ UAT):** tax entity `te_01m9mpewmsfpd83je1jy59j2n0` + `issue_invoices` บน app ทั้งสอง; บัญชี simulator เพิ่ม purposes `subscription` + `payout` (เดิมมี `one_time`); API key ใหม่ scope เฉพาะ `payouts:write`; บันทึก test ต่าง ๆ (payments/subscription/disputes/invoice/CN/payout)
- **ข้อสังเกตเชิงออกแบบ (ไม่แก้):** ฟอร์ม dashboard แสดง purpose แค่ `one_time/subscription` (`internal/dashboard/providers.go:433`) ทั้งที่ `validPurposes` มี `payout` (`internal/connectors/connectors.go:118`) — ต้องโพสต์ค่าเอง; หน้า dispute ซ่อน status/credit-note form กับ dispute ที่ source ≠ manual และ status terminal (`internal/dashboard/disputes.go:320-330`)

### G5. ตัวเลข internal port ใน UAT-ENV ไม่ตรง instance จริง
- UAT-ENV §1 ระบุ `127.0.0.1:19100` แต่ instance จริง (paymux PID 36558) ฟังที่ **19101**; 19100 เป็นของ `./bin/xpay` อีก instance — แถว §11.10 บันทึกตามที่วัดได้ (ห้ามแก้ตาราง UAT-ENV เองตามข้อห้ามเอกสาร)

### G6. checkout_url ชี้ base URL เดิม (ต่อจาก G4 ของ Phase 8)
- `checkout_url` = `https://10.252.1.8:18080/pay|s/…` (self-signed) — ทุกครั้งเปิดผ่าน path เดิมบน `http://127.0.0.1:18081` ด้วย no-redirect opener แล้ว rewrite host (ผล = 303 → หน้า sim เดียวกัน)

## Anti-Patterns / สิ่งที่ตรวจแล้วไม่พบปัญหา
- ไม่มีค่า secret ในไฟล์ที่แก้: grep ด้วย 4 กลุ่มแพตเทิร์น (API key ขึ้นต้น `pmx_test_`, signing secret ขึ้นต้น `whsec_`, ค่า setup code จริง, `postgres://`) บน `docs/UAT-CHECKLIST.md` + `.planning/phases/09-*` → ไม่พบค่าจริง (คำว่า `setup_code` ที่เห็นเป็นข้อความอธิบายของแถว Phase 8 เดิม ไม่ใช่ค่าจริง)
- ไม่มี `ยังไม่รัน (Phase 9)` เหลือ: `grep -Fc` → **0**
- `go test -count=1 ./docs/` → **exit 0** (link/anchor ทุกบรรทัดใน checklist ชี้ไฟล์+heading จริง)
- ไม่มี AI trailer ใน commit (`docs(09): …` — ตรวจด้วย `git log -1 --format=%B | grep -icE 'co-authored-by|signed-off-by|generated-by'` ตอน commit)
- ไฟล์ต้องห้าม (`pkg/hub/looseperms_test.go`, `paymux-thai/**`, `xpay-platform/**`, `.planning/STATE.md`, `.planning/ROADMAP.md`) ไม่ถูกแตะ — git diff จำกัดเฉพาะ `docs/UAT-CHECKLIST.md` + `.planning/phases/09-extended-modules-uat/*`
- ไม่มีการแก้โค้ด/สคริปต์เพื่อให้ gate ผ่าน — ทุกผลมาจากรันจริง; ทุกข้อจำกัดที่เจอ (webhook transport, OIDC ไม่ config, MCP flow) ถูกบันทึกเป็น gap ไม่ได้เดินรอบ

## Human Verification Required
- ไม่มี human-verification ใน Phase 9 — REQ ของรอบนี้ (UAT-07..10) ไม่มีข้อ "no agent assistance" (UAT-06 เป็นของ Phase 8 และยังค้างตาม §12 ของ checklist เหมือนเดิม)

## Gaps Summary
- **ปิดได้ 4/4 REQ:** UAT-07, UAT-08, UAT-09, UAT-10 (มีหลักฐาน command+exit+output ครบใน UAT-CHECKLIST §11.1–11.10)
- **งานค้างที่บันทึกตรง ๆ:** (1) simulator auto-webhook บน staging ล้มด้วย transport (G1) — lifecycle ทุกชิ้นเดินด้วยวิธีสำรองที่อ้างอิงจริง; ~~(2) MCP full OAuth `tools/call` ยังไม่รัน (G3)~~ **ปิด 2026-12-13**; (3) OIDC = not-configured ตามสภาพแวดล้อม (G2); (4) internal port ใน UAT-ENV ไม่ตรง instance จริง (G5); (5) state ที่เพิ่มบน staging (tax/purposes/key) คงไว้พร้อมรายการใน G4
- **ไม่มี:** การปั้นผล, การแก้โค้ดเพื่อให้ผ่าน, การแตะไฟล์ต้องห้าม

---
_Verified: 2026-12-12_
_Verifier: UAT engineer subagent (gsd-plan-phase skill เรียกได้แต่ orchestrator ต้องใช้ AskUserQuestion/spawn ที่ subagent รันไม่ได้ → filesystem-fallback plan ตามที่บันทึกใน 09-PLAN.md; STATE/ROADMAP ไม่ถูกแก้ — เป็นหน้าที่ orchestrator)_
