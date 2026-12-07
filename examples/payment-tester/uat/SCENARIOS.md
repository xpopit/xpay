# WT7 UAT scenario suite — expected vs actual

ชุดสถานการณ์ UAT สำหรับ `examples/payment-tester` + hub ท้องถิ่น (SQLite,
connector **Simulator**, โหมด test เท่านั้น ไม่มี production credentials)
ผสานกับ `examples/deposit-withdraw-sandbox` ในสถานการณ์ยอดคงเหลือ

- รันทั้งชุด: `bash uat/run.sh` (จาก `examples/payment-tester`) — ผลล่าสุด
  **9/9 PASS, exit 0** (รันจริงครั้งที่ 5 · log: `.re/round2/logs/WT7-uat-run5.log`)
- ผล machine-readable: `uat/results.json`
- Backend อ้างอิง: ทุกบรรทัด `path:line` ชี้ใน checkout
  `/Volumes/M2_1TB/xdev/xPay-payment-tester` (branch `feat/payment-test-app`)
- ระดับหลักฐาน: **Demo / local sandbox** (hub แยก data dir ทิ้งได้,
  simulator เป็น connector จำลอง) — ยังไม่ใช่ provider sandbox จริง/UAT รวม

## UAT-00 — bootstrap (เงื่อนไขตั้งต้น)

| | |
|---|---|
| Fixture | — |
| ขั้นตอน | `go run ./uat` boot `bin/paymux serve` บนพอร์ตว่าง + data dir ชั่วคราว → first-run `/setup` → สลับ dashboard เป็น test mode → สร้าง Simulator provider (ผูก app) → สร้าง webhook endpoint ชี้ receiver ในกระบวนการ → ตั้ง `webhook_retry_schedule=[0,1]` |
| Expected | setup สำเร็จ + ได้ test key (`pmx_test_sk_…`), app `app_…` แสดงใน dashboard, provider `pa_…` ถูกสร้าง, endpoint เผย `whsec_…`, ตั้งค่า retry ได้ 303 |
| Actual (run5) | ทุกข้อ PASS — key ออกแล้ว, `app_01m98bza6…`, `pa_01m98bza6…`, receiver `http://127.0.0.1:53159/hooks`, settings HTTP 303 |
| Backend ref | `pkg/hub/paymux.go:273` (outbound), `internal/reconcile/reconcile.go:50` (AccountJob), `internal/settings/defs.go:182` (webhook_retry_schedule) |

หมายเหตุ: ค่า `webhook_retry_schedule` **บันทึกได้แต่ยังไม่ถูกต่อเข้า
outbound** ใน build นี้ — `outbound.New` ที่ `pkg/hub/paymux.go:273` ไม่ส่ง
`RetrySchedule` จึงใช้ `DefaultRetrySchedule` (`internal/outbound/outbound.go:39`,
attempt 2 ที่ ~+60 วิ) — ดู UAT-06

## UAT-01 — success (สำเร็จ ผ่าน UI ของ payment-tester)

| | |
|---|---|
| Fixture | `fixtures/success.json` (amount 49900 minor units, INR, order_ref `uat-success-1`) |
| ขั้นตอน | spawn `payment-tester` (`go run .` + env `PAYMUX_URL/API_KEY/PAYMENT_TESTER_*`) → `POST /pay` (form ตาม fixture) → 303 ไป `checkout_url` ของ hub → `GET /pay/{id}` → 303 ไป `/sim/…` → `POST action=succeed` → 303 `/return/` → 303 กลับ `PAYMENT_TESTER_PUBLIC_URL/return?…status=succeeded` → `GET /return?payment_id=…` → `GET /api/payments/{id}` → `GET /v1/payments/{id}` (Bearer) → รอ webhook `payment.succeeded` ที่ receiver แล้วตรวจลายเซ็น |
| Expected | redirect ครบสาย, หน้า `/return` และ `/api/payments` แสดง `succeeded` + `amount_received=49900`, hub เห็นตรงกัน, webhook มาภายใน 30 วิ + ลายเซ็น HMAC ผ่าน + มี `webhook-id` |
| Actual (run5) | **PASS ทั้ง 10 checks** — payment `ssBtpjsfDrnLO4`, หน้า return 200, API `status=succeeded amount_received=49900` ทั้ง tester และ hub, webhook ลายเซ็นผ่าน, `webhook-id=evt_01m98bzambf…` |
| Backend ref | `examples/payment-tester/internal/controller/http.go:24` (POST /pay), `…/service/payments.go:25-65` (Create + idempotency `orderRef+"-payment"`), `…/controller/http.go:28` (/return), `internal/paypage/sim.go:104-120` (action=succeed), `connectors/simulator/payments.go`, `internal/outbound/outbound.go:317` (webhook-id = event id) |
| Gate | G12 (state machine), invariant 5/6 (docs/PAYMENT-INVARIANTS.md) |

## UAT-02 — ยอดไม่พอ (insufficient balance)

| | |
|---|---|
| Fixture | `fixtures/refund_over.json` (refund 999999) + ขั้นตอน sandbox: deposit 100.00 → withdraw 250.00 |
| ขั้นตอน | (ก) deposit-withdraw-sandbox: `GET /` หยิบ token → `POST /transactions kind=deposit amount=100.00` → `POST kind=withdraw amount=250.00` → `GET /` ตรวจข้อความ/ยอด<br>(ข) hub: `POST /v1/payments/{id}/refunds` amount=999999 (payment สำเร็จจาก UAT-01/เดียวกัน) → `GET /v1/payments/{id}` |
| Expected | (ก) หน้าประวัติขึ้น `ยอดเงินไม่เพียงพอ` และยอดยัง `฿100.00`<br>(ข) HTTP 409 `refund_amount_exceeds_balance` และ `amount_refunded` ยัง 0 |
| Actual (run5) | **PASS ทั้ง 5 checks** — failure row แสดง, `฿100.00` คงเดิม, hub ตอบ `HTTP 409 {"error":{"type":"refund_amount_exceeds_balance","message":"refund of 999999 exceeds the refundable balance of 49900"…}}`, `amount_refunded=0` |
| Backend ref | `examples/deposit-withdraw-sandbox/main.go:58-59` (withdraw > balance → `ยอดเงินไม่เพียงพอ`), `internal/core/refunds.go:131` (ErrRefundExceeds), `internal/httpapi/httpapi.go:389` (409 mapping) |
| Gate | invariant 6 (amount validation), G04 |

## UAT-03 — ยอดผิด (wrong amount)

| | |
|---|---|
| Fixture | `fixtures/wrong_amount_zero.json` (amount 0), `fixtures/wrong_amount_negative.json` (amount -100) |
| ขั้นตอน | (ก) sandbox: `POST /transactions` ด้วย amount `abc`, `0`, `-5`, `1.999`<br>(ข) hub: `POST /v1/payments` ด้วย amount=0 / amount=-100 / ไม่มี amount<br>(ค) payment-tester: `POST /pay amount=0` |
| Expected | (ก) ทุกค่า HTTP 422 และยอดไม่เปลี่ยน<br>(ข) HTTP 4xx พร้อมข้อความ invalid/amount is required<br>(ค) หน้า error แสดง `amount must be …` |
| Actual (run5) | **PASS ทั้ง 10 checks** — sandbox 422 ทุกค่า + ยอดยัง `฿100.00`, hub `400 amount must be a positive integer in minor units` (0 และ -100) และ `400 amount is required (integer, minor units)`, tester 200 + `contains_msg=true` (ข้อความ `>` ถูก escape เป็น `&gt;` ใน HTML จึง match คำนำหน้า) |
| Backend ref | `examples/deposit-withdraw-sandbox/main.go:73-81,128-130` (parseAmount + 422), `internal/core/payments.go:113-114` (amount ≤ 0 → ErrInvalid), `internal/httpapi/payments.go:101-104` (amount is required), `examples/payment-tester/internal/service/payments.go:26-28` (amount must be > 0) |
| Gate | invariant 6, G04 |

## UAT-04 — duplicate callback / replay

| | |
|---|---|
| Fixture | `fixtures/duplicate_create.json` (order_ref `uat-dup-1`) |
| ขั้นตอน | (ก) `POST /v1/payments` + `Idempotency-Key: uat-dup-key` ×2 → เทียบ id → นับรายการ `order_ref=uat-dup-1` ใน `GET /v1/payments?limit=50`<br>(ข) เปิด checkout → Succeed ครั้งที่ 1 → Succeed ซ้ำ → ตรวจ `amount_received` + จำนวน attempts `captured`<br>(ค) sandbox: token เดิมโพสต์ `deposit 50.00` แล้ว `withdraw 10.00` ซ้ำ → ตรวจ tx id, ยอด, จำนวนรายการ |
| Expected | replay คืน id เดิม, มี payment แค่ 1 รายการ, Succeed ซ้ำไม่เพิ่มยอด (49900) และมี attempt `captured` แค่ 1, sandbox คืน tx เดิม + ไม่เกิดรายการที่ 4 |
| Actual (run5) | **PASS ทั้ง 8 checks** — id1=id2=`1HvBuzNb0asJkR`, count=1, Succeed ซ้ำ → `amount_received=49900`, `captured=1`, sandbox `tx=3` ทั้งสองครั้ง, `balance_150=true has_entry_3=true has_entry_4=false` |
| Backend ref | `internal/httpapi/idempotency.go:49-70` (reserve key ก่อน handler + replay), `examples/deposit-withdraw-sandbox/main.go:50-52,69` (token map กันรายการซ้ำ), `connectors/simulator` (Decide ซ้ำไม่ credit ซ้ำ), `internal/outbound/outbound.go:317` (webhook-id คงเดิมทุก retry — receiver ใช้ตัวนี้ dedup) |
| Gate | G10 (idempotency), G11 (duplicate/replay), invariants 1-4 |

## UAT-05 — timeout (response หายระหว่างทาง)

| | |
|---|---|
| Fixture | `fixtures/timeout_retry.json` (order_ref `uat-timeout-1`) |
| ขั้นตอน | เปิด hang-proxy บนพอร์ตว่าง (รับ request แล้วส่งต่อ hub แต่**ไม่ส่ง response กลับ**) → `POST /v1/payments` ผ่าน proxy ด้วย `Idempotency-Key: uat-timeout-key`, client `Timeout=700ms` → รอ 500ms แล้วนับ `order_ref=uat-timeout-1` |
| Expected | client ได้ error timeout (ไม่ใช่ 2xx) ภายใน ~700ms และมี payment ของ order_ref นี้ **ไม่เกิน 1 รายการ** |
| Actual (run5) | **PASS ทั้ง 2 checks** — `context deadline exceeded (Client.Timeout exceeded while awaiting headers) elapsed=702ms`, `count=0` (run นี้ hub ยังไม่ commit รายการจากคำขอที่ timeout — ข้อจำกัดของ hang-proxy ระดับ raw TCP; ไม่มีการสร้างซ้ำ/รายการค้าง) |
| Backend ref | client timeout แบบเดียวกับ `examples/payment-tester/main.go:26` (HTTP client 30 วิ), การรับ-ค้าง connection ที่ proxy ของเทสต์เอง, กติกา "at most one" ใช้ `GET /v1/payments` นับจาก hub |
| Gate | invariant 1 (ส่วน "ไม่สร้างซ้ำ"), G10 |

## UAT-06 — retry (idempotent converge + webhook redelivery)

| | |
|---|---|
| Fixture | `fixtures/timeout_retry.json` (ใช้ซ้ำจาก UAT-05), `fixtures/retry_webhook.json` (order_ref `uat-retry-1`) |
| ขั้นตอน | (ก) `POST /v1/payments` payload/Idempotency-Key เดิมจาก UAT-05 โดยตรงกับ hub (retry หลัง timeout) → นับ `uat-timeout-1`<br>(ข) สร้าง payment `uat-retry-1` → Succeed → receiver ตั้งใจตอบ **500 ในการส่งครั้งแรก** ของ event นี้ แล้วรับครั้งถัดไป → รอ `payment.succeeded` ที่ตอบ 200 (สูงสุด 100 วิ เพราะ retry schedule default ~60 วิ) |
| Expected | retry คืน payment id (201) + มี Exactly 1 รายการ, event ที่ fail ถูกส่งซ้ำโดยมีสถานะ `[500 200]` และ **webhook-id เดิมทั้งสองครั้ง** |
| Actual (run5) | **PASS ทั้ง 6 checks** — `id=dbPBm4wF596Vjf`, `count=1`, payment retry `184aTxrvb9lw8W`, `statuses=[500 200]`, `ids=1` (webhook-id เดียว) |
| Backend ref | `internal/httpapi/idempotency.go:49-70` (replay เก็บ response แรก), `internal/outbound/outbound.go:37-39` (DefaultRetrySchedule), `internal/outbound/outbound.go:317` (webhook-id = event id → receiver dedup ได้), `internal/outbound/outbound.go:296+` (attempt: non-2xx → retry), jobs poll 1 วิ (`internal/jobs/queue.go:37,60-61`) |
| Gate | G18 (webhook delivery & retry), G10, invariants 3/8 |
| ข้อสังเกต | ตั้ง `webhook_retry_schedule=[0,1]` ผ่าน dashboard แล้ว (UAT-00) แต่ outbound ไม่ได้รับค่านี้ (ไม่มี `RetrySchedule` ใน `pkg/hub/paymux.go:273`) จึงใช้ ~60 วิ — ถือเป็น gap เล็กน้อยในการ wire ค่า setting |

## UAT-07 — restart (ข้อมูลอยู่หลัง restart หรือไม่)

| | |
|---|---|
| Fixture | — |
| ขั้นตอน | (ก) kill + start `payment-tester` ใหม่ → `GET /payments` ต้องยังเห็น payment จาก UAT-01<br>(ข) kill + start hub ใหม่ (data dir เดิม) → `GET /v1/payments/{id}` ต้องได้ status/amount เดิม<br>(ค) kill + start deposit-sandbox ใหม่ (พอร์ตเดิม) → `GET /` |
| Expected | (ก)(ข) ข้อมูลยังอยู่ (state อยู่ที่ hub/SQLite)<br>(ค) sandbox โชว์ `฿0.00` + `ยังไม่มีรายการทดสอบ` (**ข้อมูลหาย — ช่องว่างตามที่ handoff กำหนด**) |
| Actual (run5) | **PASS ทั้ง 4 checks** — list ยังเห็น id หลัง restart tester, hub กลับมา ready, `before status=succeeded amount=49900 → after status=succeeded amount=49900`, sandbox รีเซ็ตเป็น `฿0.00` + ประวัติว่าง |
| Backend ref | SQLite ผ่าน `PAYMUX_DATABASE_URL` (driver ตั้งเอง), `examples/deposit-withdraw-sandbox/main.go:40-45` (ค่า balance/history อยู่ในหน่วยความจำโปรเซสเดียว), `examples/payment-tester/README.md` ("ไม่มี DB ของตัวเอง") |
| Gate | invariant 11 ส่วน persistence; เกณฑ์ handoff WT7 "ประวัติยังอยู่หลัง restart" |

## UAT-08 — reconciliation mismatch

| | |
|---|---|
| Fixture | — (ฉีด mismatch ด้วย `sqlite3` บน data dir ชั่วคราว — ข้อมูลสังเคราะห์ใน instance ทิ้งได้เท่านั้น) |
| ขั้นตอน | (ก) `POST /dashboard/reconciliation/run` (account `pa_…`) → รอ row `rcr_…` ใน `GET /dashboard/reconciliation`<br>(ข) `sqlite3 … "UPDATE payments SET status='created'…; UPDATE payment_attempts SET status='pending' WHERE payment_id=…"` → ยืนยัน API เห็น `status=created`<br>(ค) รัน recon อีกครั้ง → ตรวจ run row (`items`/`fixed`) + `GET /dashboard/reconciliation?state=all` ต้องมี `<td>status_mismatch</td>` → รอ API กลับเป็น `succeeded` |
| Expected | run แรก `status=ok, items=0`, run ที่สอง `status=ok, items≥1, fixed≥1` + item `status_mismatch` (กรอบ default ของหน้า recon **กรองเฉพาะ item ที่ open** — `internal/dashboard/recon.go:127-131` จึงต้องดู `?state=all`), หลัง auto-fix payment กลับเป็น `succeeded` (provider ชนะ) |
| Actual (run5) | **PASS ทั้ง 7 checks** — run1 `rcr_01m98c19dw… status=ok checked=4 items=0`, API ก่อน recon `status=created`, run2 `rcr_01m98c1ad… status=ok checked=4 items=1 fixed=1`, item `status_mismatch` พบใน `?state=all`, `status=succeeded` หลัง fix |
| Backend ref | `internal/dashboard/recon.go:43` (route run), `internal/reconcile/reconcile.go:50,241-263` (AccountJob + RunAccount), `internal/store/recon.go:205-210` (ListReconAttempts — "ฝั่งเรา" คือ `payment_attempts` ไม่ใช่ `payments.status`), `internal/reconcile/reconcile.go` (reconcilePayments + `fixPayment` → `ApplyAttemptSnapshot`), `connectors/simulator/payments.go:234` (ListPayments ฝั่ง provider), `internal/recon/recon.go:8` (KindStatusMismatch) |
| Gate | G17 (reconciliation), invariant 11 |

## วิธีรันและตรวจซ้ำ

```bash
# จาก worktree /Volumes/M2_1TB/xdev/xPay-payment-tester
cd examples/payment-tester
bash uat/run.sh            # exit 0 = ทุก scenario ผ่าน
cat uat/results.json       # ผลราย check
```

- ทุก run ใช้ data dir ชั่วคราวใหม่ + master key สุ่ม + test key ที่สร้างเอง
  (ไม่อ่าน key จริงจากที่อื่น, ไม่มี network ออกนอก localhost)
- run ที่ FAIL จะเก็บ temp dir ไว้และ kill ทุก subprocess ก่อนออก
  (`cleanupAll` ใน `uat/main.go`)
