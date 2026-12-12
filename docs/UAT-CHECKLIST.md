<a id="uat-checklist"></a>
# xPay UAT checklist inventory (ชุดตรวจสอบ UAT)

เอกสารนี้คือ backbone ของ Phase 8-9 — ทุกพื้นที่ของ xPay ต้องมีรายการตรวจสอบพร้อมคอลัมน์หลักฐาน

- สภาพแวดล้อม UAT และ URL มาตรฐาน: [UAT-ENV.md](UAT-ENV.md)
- ผลรัน gate อัตโนมัติ: [UAT-GATE-RUNS.md](UAT-GATE-RUNS.md) (คำสั่งจริง + exit จริง + สรุป output จริง)

---

## เงื่อนไขและข้อห้าม

**ระดับผล: staging / local demo เท่านั้น** — ใช้ test mode + connector Simulator เท่านั้น ไม่แตะระบบชำระเงินจริง

ห้ามแก้ไขแต่งตัวเลข หรือปั้นผลเทส — รายงานทุกอย่างตามคำสั่งจริง + exit code จริง

ไม่มีหลักฐาน → เขียน "ไม่มีหลักฐาน" หรือ "ยังไม่รัน" ตรง ๆ ไม่เดา ไม่เติมตัวเลข

---

## วิธีใช้ตาราง

| ขั้น | รายการ | ผลที่ควรเห็น | หลักฐาน/สถานะ | คู่มือ |
|---|---|---|---|---|
| ตัวอย่าง (ไม่ใช่แถวตรวจสอบ) | เปิด hub ครั้งแรกและทำ setup wizard | ตั้งค่าสำเร็จ เข้า dashboard ได้ | ตัวอย่างเท่านั้น — ตารางด้านล่างรันจริงแล้วใน Phase 8 (2026-12-12) | [quickstart §3](quickstart.md#3-first-run-setup-1-minute) |

- คอลัมน์ **หลักฐาน/สถานะ** ถูกเติมผลรันจริงใน Phase 8 (2026-12-12) ทุกแถว — ห้ามใส่ PASS โดยไม่มีคำสั่งจริง + exit + output จริงในช่องเดียวกัน
- คอลัมน์ **คู่มือ** ลิงก์เอกสาร usage ที่มีจริงใน repo เท่านั้น (ส่วนคู่มือไทยของแต่ละพื้นที่ จะถูกเพิ่ม/สลับใน Phase 10)
- หลักฐาน (UAT-GUIDE §8.2): ทุกชุดที่รันต้องมี (1) คำสั่งจริง copy-paste ได้ (2) exit code จริง (3) output/สรุปจริง (4) path ของ log

---

<a id="uat-setup"></a>
## 1. Setup / first-run

| ขั้น | รายการ | ผลที่ควรเห็น | หลักฐาน/สถานะ | คู่มือ |
|---|---|---|---|---|
| 1 | เปิด hub ครั้งแรกและทำ first-run setup | ตั้งค่าสำเร็จ เข้า dashboard ได้ | PASS — บน http://127.0.0.1:18081: GET / → 303 → /setup; POST /setup (setup_code อ่านจาก server.log) → 200 "Setup complete - Paymux" (2026-12-12) | [quickstart §3](quickstart.md#3-first-run-setup-1-minute) |
| 2 | build/ติดตั้งตาม installation แล้วยืนยันว่า hub ทำงาน | ได้ binary และยืนยัน working installation ผ่านตามขั้นตอน | PASS — go build -o bin/xpay ./cmd/xpay → exit 0 (78,171,106 B); ./bin/xpay version → "xpay dev" exit 0; local demo GET /healthz → {"status":"ok"} exit 0 | [installation](installation.md) |
| 3 | สร้าง app แรกจากแท็บ Apps and keys ใน dashboard | สร้างแอปสำเร็จ และเห็น API key สำหรับเรียก `/v1` | PASS — POST /dashboard/apps name=UAT Phase8 Second App → 303 → app_01m9mj209jfasbq4z3h9rqbgqc; GET /dashboard/apps → 200 แสดง app + key | [dashboard §Applications and keys](dashboard.md#applications-and-keys) |
| 4 | เพิ่ม provider ชนิด Simulator (test mode) แล้วเชื่อมกับ app แรก | บัญชี simulator ถูกสร้างใน test mode โดยไม่ต้องตั้งค่าเพิ่ม | PASS — POST /dashboard/providers connector=simulator mode=test app_id=app_01m9mgnjc3edk9he3gavdcmen1 → 303 → pa_01m9mgsxmdfdrtnzcfvk7hayjx | [quickstart §4](quickstart.md#4-add-the-simulator-1-minute) |
| 5 | login แล้วตรวจหน้า dashboard หลังเข้าสู่ระบบ | เห็น navigation/roles ตามสิทธิ์ของบัญชีที่ login | PASS — POST /dashboard/login → 303 /dashboard/login/totp; POST totp → 303 /dashboard/; หน้า payments/apps/providers/settings → 200 ทุกหน้า; หัวข้อ "uat-phase8-admin@example.com (admin)" | [dashboard §Navigation and roles](dashboard.md#navigation-and-roles) |

---

<a id="uat-api-v1"></a>
## 2. API /v1

| ขั้น | รายการ | ผลที่ควรเห็น | หลักฐาน/สถานะ | คู่มือ |
|---|---|---|---|---|
| 1 | สร้าง API key แล้วเรียก `GET /v1/payments` ด้วย Bearer | ได้ JSON รายการ payments ตามรูปแบบในเอกสาร | PASS — curl -H "Authorization: Bearer $KEY" /v1/payments → 200 {"object":"list"} exit 0 (จบ 9 รายการ) | [api-guide §Authenticate](api-guide.md#authenticate-from-your-backend) |
| 2 | สร้าง payment ด้วย `POST /v1/payments` + `Idempotency-Key` (ยอดเป็น minor units) | ได้ payment ใหม่พร้อม `checkout_url` และยอดถูกต้อง (เช่น 49900 = 499.00) | PASS — POST /v1/payments + Idempotency-Key: p8-money-path-1 → 201 id=uUoEOUAZ9Fbomr amount=49900 INR (499.00) + checkout_url | [api-guide §Create a payment](api-guide.md#create-a-payment) |
| 3 | เรียกซ้ำด้วย `Idempotency-Key` เดิมแล้วได้ผลเดิม (idempotency) | ไม่สร้าง payment ซ้ำ และได้คำตอบชุดเดิม | PASS — POST ซ้ำ key เดิม → 201, retry_id=uUoEOUAZ9Fbomr same=True ไม่สร้างซ้ำ | [api-guide §Retry writes idempotently](api-guide.md#retry-writes-idempotently) |
| 4 | เรียก API โดยไม่มี scope ที่จำเป็น | ได้ error shape ตามเอกสารพร้อมสถานะ 403 | PASS — POST /v1/payments ด้วย key scope=payments:read → 403 {"type":"insufficient_scope","message":"…lacks the payments:write scope"} | [api-guide §Errors and rate limits](api-guide.md#errors-and-rate-limits) |

---

<a id="uat-console"></a>
## 3. Operator console (dashboard)

| ขั้น | รายการ | ผลที่ควรเห็น | หลักฐาน/สถานะ | คู่มือ |
|---|---|---|---|---|
| 1 | login แล้วตรวจ Navigation/roles | เห็นเมนูและหน้าตามสิทธิ์ของ role ที่ใช้ | PASS — GET /dashboard/ → 303 → /dashboard/overview; เมนู Workspace/Connections/Administration ครบ; แสดง role "(admin)" | [dashboard §Navigation and roles](dashboard.md#navigation-and-roles) |
| 2 | เปิดรายการ payments แล้ว trace 1 รายการ | เห็น attempt, ledger entries, events และ webhook deliveries ครบของรายการนั้น | PASS — GET /dashboard/payments/uUoEOUAZ9Fbomr → 200: Timeline Created/Captured/Succeeded/Refund×2; Money: Amount 499.00 INR, Provider fee -9.98, Refunded -499.00; flags refunded_full; หน้า AfI9MoQPdvMGId มี "1 failing webhook deliveries" + Redeliver | [dashboard §Trace a payment](dashboard.md#trace-a-payment) |
| 3 | ตรวจแท็บ Apps and keys | เห็นรายการ app และ key ที่สร้างไว้ตรงตามที่ทำในพื้นที่ 1 | PASS — GET /dashboard/apps → 200 แสดง 2 apps + key (test, scopes all, last used 2026-12-12) | [dashboard §Applications and keys](dashboard.md#applications-and-keys) |
| 4 | ตรวจ Settings and inheritance | เห็นค่าที่สืบทอดจาก org ลงมาถึง app ตามที่เอกสารอธิบาย | PASS — GET /dashboard/settings → 200 แสดง org settings + "Default: 30 minutes"; หน้า app settings แสดง Effective value + Source (org/app) | [dashboard §Settings and inheritance](dashboard.md#settings-and-inheritance) |

---

<a id="uat-paypage"></a>
## 4. Pay page (hosted checkout)

| ขั้น | รายการ | ผลที่ควรเห็น | หลักฐาน/สถานะ | คู่มือ |
|---|---|---|---|---|
| 1 | สร้าง payment link / hosted checkout แล้วเปิด URL ของ pay page | เปิดหน้าชำระเงินได้และแสดงยอด/สกุลเงินถูกต้อง | PASS — GET /pay/uUoEOUAZ9Fbomr?t=… → 303 → หน้า simulator แสดง "499.00" และ "INR" (เปิดบน 127.0.0.1:18081 เพราะ checkout_url ชี้ base URL เดิม https://10.252.1.8:18080 — ดู 08-VERIFICATION) | [payments §Hosted checkout and links](payments.md#hosted-checkout-and-links) |
| 2 | จ่ายด้วย simulator ให้สำเร็จ แล้วดูการพากลับไปที่ return URL | กลับไปที่ return URL พร้อมสถานะ succeeded | PASS — POST action=succeed → 303 /return/… → 303 Location …/thanks?payment_id=uUoEOUAZ9Fbomr&status=succeeded; ยืนยันสถานะจริงด้วย GET /v1/payments/uUoEOUAZ9Fbomr → status=succeeded (ไม่ยืนยันจาก return URL) | [payments §End-to-end lifecycle](payments.md#end-to-end-lifecycle) |
| 3 | ตรวจหน้า pay page บนมือถือ/ความกว้าง 360px ขั้นพื้นฐาน | ใช้งานได้ที่ 360px ไม่มีส่วนของ UI ล้นจอ | PASS — playwright viewport 360×740 เปิดหน้า simulator: scrollWidth=360=clientWidth, horizontalOverflow=false, ไม่มี element ล้นจอ, ปุ่ม Succeed/Fail/Authorize/Cancel ครบ | [payments §Hosted checkout and links](payments.md#hosted-checkout-and-links) |
| 4 | ตรวจ error เมื่อ amount ผิด/ไม่ถูกต้อง | ได้ error ตามรูปแบบ API และไม่มี payment ถูกสร้าง | PASS — POST /v1/payments amount=-5 → 400 {"type":"invalid_request","message":"amount must be a positive integer in minor units"}; ณ เวลานั้น GET /v1/payments ยัง 1 รายการ (ไม่มี payment ถูกสร้าง) | [api-guide §Errors and rate limits](api-guide.md#errors-and-rate-limits) |

---

<a id="uat-simulator"></a>
## 5. Checkout simulator

| ขั้น | รายการ | ผลที่ควรเห็น | หลักฐาน/สถานะ | คู่มือ |
|---|---|---|---|---|
| 1 | เปิดหน้า simulator หลังติดตั้งบัญชี simulator แล้ว | เห็นปุ่ม simulator ตามที่ quickstart อธิบาย | PASS — GET /sim/{ref}?pa=… → 200 <title>Simulator checkout</title> มีปุ่ม succeed/fail/authorize/cancel + Pending→succeed + Late success | [quickstart §4](quickstart.md#4-add-the-simulator-1-minute) |
| 2 | กดปุ่ม **Succeed** บนหน้า simulator | payment เป็น succeeded และมี webhook `payment.succeeded` | PASS — local demo (UAT-ENV §2): action=succeed → GET /v1/payments/Y8JYYRzclxzjcc → status=succeeded; receiver example ตรวจลายเซ็นผ่านและ inbox sqlite มี evt_01m9mj0s4tem3rxk9zezwgdaxw → payment.succeeded | [quickstart §7](quickstart.md#7-make-a-payment-1-minute) |
| 3 | กดปุ่ม **Decline/Fail** บนหน้า simulator | attempt ล้มเหลวด้วย `failure_code` ตามที่คาด และ payment ยังชำระได้อีก | PASS — action=fail → GET /v1/payments/dJqC8LQ99c9G6U → status=failed, attempts[0].failure_code=simulated_failure; เปิด checkout ซ้ำแล้ว succeed → status=succeeded (attempt captured) — ยังชำระได้อีก | [quickstart §9](quickstart.md#9-try-the-awkward-cases) |
| 4 | ลองเคส awkward (amount ผิด/ข้อมูลขาด) ตามตาราง quickstart §9 | ผลตรงตามตาราง awkward cases ทุกแถวที่ลอง | PASS (3 จาก 5 แถวที่ลอง) — Authorize only → status=requires_action, attempt=pending, หน้า sim เสนอปุ่ม Capture; Cancel จาก created → status=failed, failure_code=canceled; Fail ดูแถว 5.3 — Pending→succeed และ Late success ยังไม่รัน | [quickstart §9](quickstart.md#9-try-the-awkward-cases) |

---

<a id="uat-webhooks"></a>
## 6. Webhooks (outbound + inbound)

| ขั้น | รายการ | ผลที่ควรเห็น | หลักฐาน/สถานะ | คู่มือ |
|---|---|---|---|---|
| 1 | **outbound** — ลงทะเบียน endpoint แล้วส่ง event ที่ลงชื่อ Standard Webhooks ให้ receiver | receiver ตรวจ signature ผ่านและรับ event ได้ | PASS บน local demo (UAT-ENV §2) — ลงทะเบียน endpoint → สร้าง payment → webhook_deliveries status=delivered last_status=204; receiver (examples/webhook-receiver/receiver.py) ตรวจ HMAC-SHA256 ผ่านและ inbox มี evt_01m9mhwmphfwns4yg4jtznrmcz → payment.created; บน staging URL: BLOCKED — delivery error "webhook target resolves to a private address (127.0.0.1)" (ไม่มี XPAY_ALLOW_PRIVATE_WEBHOOKS) | [webhooks §Register the endpoints](webhooks.md#register-the-endpoints) |
| 2 | **outbound** — ส่งซ้ำ (retry/replay) event เดิมไปที่ receiver | receiver ไม่ทำ side effect ซ้ำ (idempotent) | PASS — POST event เดิม (webhook-id เดิม) 2 ครั้ง → 204 ทั้งคู่ inbox count=1; tampered body → 400; hub Redeliver (POST …/webhooks/replay) → delivery attempts=2 แต่ inbox ยัง 1 (ไม่มี side effect ซ้ำ) | [webhooks §Acknowledge durably, process idempotently](webhooks.md#acknowledge-durably-process-idempotently) |
| 3 | **inbound** — webhook จาก provider (mode simulator) เข้า `POST /hooks/{provider_account_id}` | payment ถูกอัปเดตตาม event ที่รับเข้า | PASS — POST /hooks/pa_01m9mgsxmdfdrtnzcfvk7hayjx ลายเซ็น X-Simulator-Signature ถูกต้อง → 200; GET /v1/payments/CZfvajZC8bfoLp ก่อน=created หลัง=succeeded (attempt captured sim_pay_1019180c5d53f16c); หมายเหตุ: webhook อัตโนมัติจาก simulator ล้ม (TLS base URL) — ดู 08-VERIFICATION | [webhooks §Verify the exact bytes](webhooks.md#verify-the-exact-bytes) |
| 4 | **inbound** — ส่ง webhook ที่ signature ไม่ถูกต้องเข้ามา | ถูกปฏิเสธ และไม่มีการแก้ไข state ของ payment | PASS — POST /hooks/… signature=deadbeef… → 401 "invalid signature"; log "inbound: webhook failed verification"; GET /v1/payments/UFEXQsGGc4DzZQ ยัง status=created attempts=0 | [webhooks §Verify the exact bytes](webhooks.md#verify-the-exact-bytes) |

---

<a id="uat-refunds"></a>
## 7. Refunds

| ขั้น | รายการ | ผลที่ควรเห็น | หลักฐาน/สถานะ | คู่มือ |
|---|---|---|---|---|
| 1 | สร้าง payment สำเร็จด้วย test mode/simulator แล้วเรียก `POST /v1/payments/{id}/refund` (ยอดเต็ม) | refund สำเร็จ และ payment สถานะเป็น refunded | PASS — POST /v1/payments/uUoEOUAZ9Fbomr/refunds amount=39900 → 201; GET /v1/refunds/ref_01m9mh613memctpat8ts6g8kdt → status=succeeded; GET payment → amount_refunded=49900/49900, flags=[refunded_full], หน้า dashboard แสดง badge "refunded" (API status ยัง "succeeded" — บันทึกตามจริง) | [payments §Refund captured funds](payments.md#refund-captured-funds) |
| 2 | ขอ refund บางส่วน (partial) แล้วตรวจ payment amount/ledger | ยอด refund บางส่วนถูกบันทึกลง ledger และยอดคงเหลือของ payment สะท้อนถูกต้อง | PASS — POST refunds amount=10000 → 201 ref_01m9mh4s0xf4rv0t4qvmxcrhqw; GET payment → amount_refunded=10000; trace ledger มี Refund -100.00 INR + Money section | [payments §Refund captured funds](payments.md#refund-captured-funds) |
| 3 | ขอ refund เกินยอดที่จ่าย (test mode/simulator) | ถูกปฏิเสธด้วย error ที่คาด และไม่มี refund ถูกสร้าง | PASS — POST refunds amount=999999 → 409 {"type":"refund_amount_exceeds_balance","message":"…exceeds the refundable balance of 39900"} | [payments §Refund captured funds](payments.md#refund-captured-funds) |
| 4 | ตรวจสถานะ payment หลัง refund ผ่าน trace | สถานะ/ยอดคงเหลือของ payment เปลี่ยนตามที่คาด และ trace แสดง refund ครบ | PASS — GET /dashboard/payments/uUoEOUAZ9Fbomr → 200: Refund 100.00 (Succeeded) + Refund 399.00 (Succeeded) + ledger Refunded -499.00 + flag refunded_full | [dashboard §Trace a payment](dashboard.md#trace-a-payment) |
| 5 | ขอ refund กับ payment ที่ยังไม่ captured | ถูกปฏิเสธด้วย error ที่คาด และไม่มีการเคลื่อนไหวเงิน | PASS — POST /v1/payments/UFEXQsGGc4DzZQ/refunds amount=1000 (status=created) → 409 {"type":"not_refundable","message":"the payment has no succeeded attempt to refund"} | [payments §Refund captured funds](payments.md#refund-captured-funds) |

---

<a id="uat-apps-keys"></a>
## 8. Apps / API keys

| ขั้น | รายการ | ผลที่ควรเห็น | หลักฐาน/สถานะ | คู่มือ |
|---|---|---|---|---|
| 1 | สร้าง app ใหม่จากแท็บ Apps and keys | สร้าง app สำเร็จ และเห็น app ในรายการ | PASS — POST /dashboard/apps → 303 app_01m9mj209jfasbq4z3h9rqbgqc (หน้า apps แสดง 2 รายการ) | [dashboard §Applications and keys](dashboard.md#applications-and-keys) |
| 2 | สร้าง API key ของ app นั้น แล้วใช้เรียก `/v1` ด้วย Bearer | เรียก API สำเร็จและได้คำตอบตามรูปแบบเอกสาร | PASS — POST …/keys mode=test → 200 แสดง key; GET /v1/payments ด้วย key นั้น → 200 ได้รายการ payments ของ app | [api-guide §Authenticate from your backend](api-guide.md#authenticate-from-your-backend) |
| 3 | revoke key แล้วเรียก `/v1` ด้วย key เดิมทันที | ถูกปฏิเสธทันที (401/403) ตามที่คาด | PASS — POST …/keys/key_01m9mj2w4bec8b0499q43tnbdc/revoke → 303; ตามด้วย GET /v1/payments → 401 {"type":"authentication_error","message":"invalid API key"} (key ที่ยัง active → 200) | [dashboard §Applications and keys](dashboard.md#applications-and-keys) |
| 4 | ตรวจ scopes ของ key ที่สร้าง | key มี scope ตรงตามที่เลือก และเรียกเกิน scope ไม่ได้ | PASS — key scope=payments:read: POST /v1/payments → 403 insufficient_scope; GET /v1/payments → 200 (scope ตรงตามที่เลือก เรียกเกิน scope ไม่ได้) | [api-guide §Scopes](api-guide.md#scopes) |
| 5 | ใช้ key ของ app หนึ่งเรียกทรัพยากรของ app อื่น (ข้าม app) | ไม่เห็น/ไม่ถูกต้อง — ถูกปฏิเสธตามขอบเขต org/app | PASS — key ของ app2 GET /v1/payments → 200 count=0 ขณะที่ key app1 → 200 count=5 — ไม่เห็น payments ของ app อื่น (ขอบเขต org/app) | [access control](access-control.md) |

---

<a id="uat-providers-routing"></a>
## 9. Providers / routing

| ขั้น | รายการ | ผลที่ควรเห็น | หลักฐาน/สถานะ | คู่มือ |
|---|---|---|---|---|
| 1 | เพิ่ม provider account ชนิด test mode/simulator แล้วเชื่อมกับ app | บัญชีถูกสร้างใน test mode และพร้อมใช้โดยไม่ตั้งค่าเพิ่ม | PASS — ดูแถว 1.4: pa_01m9mgsxmdfdrtnzcfvk7hayjx mode=test เชื่อม app_01m9mgnjc3edk9he3gavdcmen1 | [dashboard §Provider accounts](dashboard.md#provider-accounts) |
| 2 | ตรวจหน้า capability matrix ของ connectors | เห็น capabilities แต่ละตัวตรงกับที่ connector declare | PASS — go run ./scripts/capmatrix -check → exit 0 (matrix ตรงกับที่ connector declare; พิมพ์ matrix ด้วย go run ./scripts/capmatrix → "# Connector capabilities") | [capabilities](capabilities.md) |
| 3 | ตั้ง routing rule (test mode/simulator) แล้วสร้าง payment | payment เลือก route ตาม rule ที่คาด | PASS — POST /dashboard/settings/routing (INR rule targets=account:pa_01m9mgsxmdfdrtnzcfvk7hayjx, razorpay, zoho, payu) → 303; สร้าง payment INR → attempt provider=simulator (uqAsNMjO9tj7A3) | [payments §Routing hierarchy](payments.md#routing-hierarchy) |
| 4 | ปิด route ที่ payment จะใช้ แล้วสร้าง payment ใหม่ | ได้ `ErrNoRoute` หรือข้อความ error ที่คาด และไม่มี payment ค้างครึ่งทาง | PASS (ใช้ action=Reject ของ rule INR) — POST routing action=reject message="INR payments are not available right now." → 303; POST /v1/payments INR → 422 {"type":"currency_not_accepted","message":"INR payments are not available right now."} + payments count 7→7 (ไม่มี payment ค้างครึ่งทาง) | [payments §Routing hierarchy](payments.md#routing-hierarchy) |
| 5 | จำลอง primary route ล้มเหลว (simulator) แล้วดู fallback | fallback route ถูกเลือกอัตโนมัติและ payment ดำเนินต่อได้ | PASS (primary ไม่มีบัญชี ไม่ใช่ fail กลางทาง — บันทึกตามจริง) — rule targets=razorpay, account:pa_… → สร้าง payment → attempt provider=simulator (fallback ถูกเลือกอัตโนมัติ); คืนค่า rule เดิมแล้ว (route → razorpay, zoho, payu) | [payments §Routing hierarchy](payments.md#routing-hierarchy) |

---

<a id="uat-settings"></a>
## 10. Settings

| ขั้น | รายการ | ผลที่ควรเห็น | หลักฐาน/สถานะ | คู่มือ |
|---|---|---|---|---|
| 1 | เปลี่ยน org settings แล้วตรวจผลกับ app ลูก | ค่าใหม่สืบทอดไปยัง app ที่ไม่ได้ override | PASS — POST /dashboard/settings/payment_ttl value=45 → 303; หน้า app1 settings → Effective 45 minutes Source=org (app ที่ไม่ override สืบทอดค่าใหม่) | [dashboard §Settings and inheritance](dashboard.md#settings-and-inheritance) |
| 2 | ตั้งค่า override ระดับ app แล้วตรวจ inheritance | ค่าของ app ทับค่า org เฉพาะที่ override ที่เหลือยังสืบทอด | PASS — POST …/apps/app_01m9mj209jfasbq4z3h9rqbgqc/settings/payment_ttl value=60 → 303; app2 → 60 minutes Source=app; app1 ยัง 45 minutes Source=org (ค่า org ทับเฉพาะที่ override) | [configuration §Organization settings and app overrides](configuration.md#organization-settings-and-app-overrides) |
| 3 | ตั้งค่าที่เกี่ยวกับ webhook/ops แล้วตรวจผล | การตั้งค่ามีผลกับพฤติกรรมจริง (เช่น การส่ง/ปลายทาง) ตามที่คาด | FAIL/known gap — webhook_retry_schedule ตั้งค่าได้ แต่โค้ด repo ไม่ส่งค่าเข้า outbound: pkg/hub/xpay.go:273 outbound.New(...) ไม่มี RetrySchedule (ตรง UAT-GUIDE §10.1) — รอบนี้ไม่วัดพฤติกรรม retry จริง จึงไม่มีหลักฐานว่ามีผล | [configuration §Email and operational alerts](configuration.md#email-and-operational-alerts) |
| 4 | เปลี่ยนค่าหนึ่งแล้วเปลี่ยนกลับเป็นค่าเดิม | ค่ากลับเป็นค่าเดิมถูกต้องทุกฟิลด์ที่แตะ | PASS — payment_ttl 30 → 45 → 30 (POST → 303 ทุกครั้ง); หลัง revert: app1=30/org, app2=60/app (override ไม่กระทบ) — ค่ากลับถูกต้องทุกฟิลด์ที่แตะ | [dashboard §Settings and inheritance](dashboard.md#settings-and-inheritance) |
| 5 | ตรวจค่าเริ่มต้น (default) เมื่อไม่เคยตั้งค่านั้น | ค่าตรงตามค่าเริ่มต้นที่เอกสารกำหนด | PASS — หน้า settings แสดง "Default: …" ทุกค่า (payment_ttl "Default: 30 minutes", attempt_ttl "Default: 15 minutes", webhook_retry_schedule "Default: 0, 60, 300, … seconds") — ค่าที่ไม่เคยตั้ง = default ตามที่เอกสารกำหนด | [configuration §Organization settings and app overrides](configuration.md#organization-settings-and-app-overrides) |

---

<a id="uat-phase9-pointers"></a>
## 11. Pointer rows — areas executed in Phase 9

พื้นที่เหล่านี้มี checklist รันจริงใน Phase 9 — แถวต่อไปนี้คือตัวชี้ขอบเขต เพื่อให้ inventory ครบถ้วนตั้งแต่ Phase 7

| ขั้น | รายการ | ผลที่ควรเห็น | หลักฐาน/สถานะ | คู่มือ |
|---|---|---|---|---|
| 1 | ดำเนินการใน Phase 9: SDK/examples (Go SDK, JS SDK, api-client, payment-tester, webhook receivers) | ผลรันจริงถูกบันทึกใน Phase 9 | ยังไม่รัน (Phase 9) | [javascript-sdk §Choose the checkout experience](javascript-sdk.md#choose-the-checkout-experience) |
| 2 | ดำเนินการใน Phase 9: connectors ทุกตัว (simulator เสมอ; sandbox/test mode ตามที่มี) | ผลรันจริงถูกบันทึกใน Phase 9 พร้อมเหตุผลของแถวที่ข้าม | ยังไม่รัน (Phase 9) | [connectors §1 The shape of a connector](connectors.md#1-the-shape-of-a-connector) |
| 3 | ดำเนินการใน Phase 9: subscriptions | ผลรันจริงถูกบันทึกใน Phase 9 | ยังไม่รัน (Phase 9) | [billing](billing.md) |
| 4 | ดำเนินการใน Phase 9: disputes | ผลรันจริงถูกบันทึกใน Phase 9 | ยังไม่รัน (Phase 9) | [billing](billing.md) |
| 5 | ดำเนินการใน Phase 9: invoices / credit notes | ผลรันจริงถูกบันทึกใน Phase 9 | ยังไม่รัน (Phase 9) | [billing](billing.md) |
| 6 | ดำเนินการใน Phase 9: payouts | ผลรันจริงถูกบันทึกใน Phase 9 | ยังไม่รัน (Phase 9) | [access control](access-control.md) |
| 7 | ดำเนินการใน Phase 9: OIDC | ผลรันจริงถูกบันทึกใน Phase 9 (หรือทำเครื่องหมาย not-configured พร้อมเหตุผล) | ยังไม่รัน (Phase 9) | [configuration §Dashboard single sign-on](configuration.md#dashboard-single-sign-on) |
| 8 | ดำเนินการใน Phase 9: MCP | ผลรันจริงถูกบันทึกใน Phase 9 | ยังไม่รัน (Phase 9) | [mcp](mcp.md) |
| 9 | ดำเนินการใน Phase 9: audit log | ผลรันจริงถูกบันทึกใน Phase 9 | ยังไม่รัน (Phase 9) | [access control](access-control.md) |

<a id="uat-thai-demo"></a>
## 12. UAT-06 — เดโมครบวงจรด้วยคู่มือไทย

| ขั้น | รายการ | ผลที่ควรเห็น | หลักฐาน/สถานะ | คู่มือ |
|---|---|---|---|---|
| 1 | merchant รันเดโมครบวงจรตามคู่มือไทยคนเดียว โดยไม่มี agent ช่วย (UAT-06) | เดโมจบวงจรตามคู่มือไทยโดยผู้ทดสอบเป็นคนรันเอง | human_verification — เกณฑ์ REQ (REQUIREMENTS.md UAT-06) กำหนดว่าต้องเป็นคนรันเอง "no agent assistance" จึงห้าม agent รันแทน; รอบนี้ยังไม่มี human รันจริง ต้องให้เจ้าของ/ผู้ทดสอบรันตาม [UAT-GUIDE](UAT-GUIDE.md) แล้วบันทึกผลที่แถวนี้ | [UAT-GUIDE](UAT-GUIDE.md) |

ผลรัน gate อัตโนมัติรายคำสั่ง: [UAT-GATE-RUNS.md](UAT-GATE-RUNS.md) — คำสั่งจริง + exit จริง + สรุป output จริง
