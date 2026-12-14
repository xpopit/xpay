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
| ตัวอย่าง (ไม่ใช่แถวตรวจสอบ) | เปิด hub ครั้งแรกและทำ setup wizard | ตั้งค่าสำเร็จ เข้า dashboard ได้ | ตัวอย่างเท่านั้น — ตารางด้านล่างรันจริงแล้วใน Phase 8 (2026-12-12) | [คู่มือไทย §ตั้งค่าครั้งแรก](th-setup.md#ตั้งค่าครั้งแรก) |

- คอลัมน์ **หลักฐาน/สถานะ** ถูกเติมผลรันจริงใน Phase 8 (2026-12-12) ทุกแถว — ห้ามใส่ PASS โดยไม่มีคำสั่งจริง + exit + output จริงในช่องเดียวกัน
- คอลัมน์ **คู่มือ** ชี้ไปที่ section ของคู่มือไทยของแต่ละพื้นที่ (`docs/th-*.md` — Phase 10) ทุกแถว; เอกสารต้นฉบับภาษาอังกฤษ link ได้จากคู่มือไทยแต่ละฉบับ
- หลักฐาน (UAT-GUIDE §8.2): ทุกชุดที่รันต้องมี (1) คำสั่งจริง copy-paste ได้ (2) exit code จริง (3) output/สรุปจริง (4) path ของ log
- คำย่อ exit ในช่องหลักฐาน (เติมเมื่อ 2026-12-14): **`ซ้ำ 2026-12-14`** = รันซ้ำจริงตอนเติม exit — raw log ของรอบรันอยู่ที่ `.re/round2/logs/uat-checklist-exit-fill-20261214.log` (คำสั่ง + `exit=N` ทุกบรรทัด, redact ตาม UAT-GUIDE §8.1; `.re/` gitignored); **`08-VERIF` / `09-VERIF`** = exit บันทึกจริงจากรอบ Phase 8/9 จากตาราง "คำสั่งหลัก + exit (ทุกอันรันจริงในรอบนี้)" ใน `.planning/phases/08-core-money-path-uat/08-VERIFICATION.md` และ `.planning/phases/09-extended-modules-uat/09-VERIFICATION.md` — **log ต้นฉบับแบบ transcript per-command (`tee` + `echo exit=$?`) ของรอบ 2026-12-12/13 ไม่มีแล้ว**; ที่เหลือจาก รอบ คือ สองตารางดังกล่าว + artifacts `/tmp/p8-*`, `/tmp/p9-*` (tmpfs อาจหายได้)

---

<a id="uat-setup"></a>
## 1. Setup / first-run

| ขั้น | รายการ | ผลที่ควรเห็น | หลักฐาน/สถานะ | คู่มือ |
|---|---|---|---|---|
| 1 | เปิด hub ครั้งแรกและทำ first-run setup | ตั้งค่าสำเร็จ เข้า dashboard ได้ | PASS — บน http://127.0.0.1:18081: GET / → 303 → /setup; POST /setup (setup_code อ่านจาก server.log) → 200 "Setup complete - Paymux" (2026-12-12); exit 0 (08-VERIF) | [คู่มือไทย §ตั้งค่าครั้งแรก](th-setup.md#ตั้งค่าครั้งแรก) |
| 2 | build/ติดตั้งตาม installation แล้วยืนยันว่า hub ทำงาน | ได้ binary และยืนยัน working installation ผ่านตามขั้นตอน | PASS — go build -o bin/xpay ./cmd/xpay → exit 0 (78,171,106 B); ./bin/xpay version → "xpay dev" exit 0; local demo GET /healthz → {"status":"ok"} exit 0 | [คู่มือไทย §ติดตั้งและสร้างโปรแกรม](th-setup.md#ติดตั้งและสร้างโปรแกรม) |
| 3 | สร้าง app แรกจากแท็บ Apps and keys ใน dashboard | สร้างแอปสำเร็จ และเห็น API key สำหรับเรียก `/v1` | PASS — POST /dashboard/apps name=UAT Phase8 Second App → 303 → app_01m9mj209jfasbq4z3h9rqbgqc; GET /dashboard/apps → 200 แสดง app + key; exit 0 (ซ้ำ 2026-12-14) | [คู่มือไทย §สร้างแอปแรกและเก็บ-api-key](th-setup.md#สร้างแอปแรกและเก็บ-api-key) |
| 4 | เพิ่ม provider ชนิด Simulator (test mode) แล้วเชื่อมกับ app แรก | บัญชี simulator ถูกสร้างใน test mode โดยไม่ต้องตั้งค่าเพิ่ม | PASS — POST /dashboard/providers connector=simulator mode=test app_id=app_01m9mgnjc3edk9he3gavdcmen1 → 303 → pa_01m9mgsxmdfdrtnzcfvk7hayjx; exit 0 (ซ้ำ 2026-12-14) | [คู่มือไทย §เพิ่มบัญชี-simulator](th-setup.md#เพิ่มบัญชี-simulator) |
| 5 | login แล้วตรวจหน้า dashboard หลังเข้าสู่ระบบ | เห็น navigation/roles ตามสิทธิ์ของบัญชีที่ login | PASS — POST /dashboard/login → 303 /dashboard/login/totp; POST totp → 303 /dashboard/; หน้า payments/apps/providers/settings → 200 ทุกหน้า; หัวข้อ "uat-phase8-admin@example.com (admin)"; exit 0 (ซ้ำ 2026-12-14) | [คู่มือไทย §เข้าสู่ระบบและเซสชัน](th-console.md#เข้าสู่ระบบและเซสชัน) |

---

<a id="uat-api-v1"></a>
## 2. API /v1

| ขั้น | รายการ | ผลที่ควรเห็น | หลักฐาน/สถานะ | คู่มือ |
|---|---|---|---|---|
| 1 | สร้าง API key แล้วเรียก `GET /v1/payments` ด้วย Bearer | ได้ JSON รายการ payments ตามรูปแบบในเอกสาร | PASS — curl -H "Authorization: Bearer $KEY" /v1/payments → 200 {"object":"list"} exit 0 (จบ 9 รายการ) | [คู่มือไทย §ยืนยันตัวตนด้วย-bearer](th-api.md#ยืนยันตัวตนด้วย-bearer) |
| 2 | สร้าง payment ด้วย `POST /v1/payments` + `Idempotency-Key` (ยอดเป็น minor units) | ได้ payment ใหม่พร้อม `checkout_url` และยอดถูกต้อง (เช่น 49900 = 499.00) | PASS — POST /v1/payments + Idempotency-Key: p8-money-path-1 → 201 id=uUoEOUAZ9Fbomr amount=49900 INR (499.00) + checkout_url; exit 0 (08-VERIF) | [คู่มือไทย §สร้าง-payment](th-api.md#สร้าง-payment) |
| 3 | เรียกซ้ำด้วย `Idempotency-Key` เดิมแล้วได้ผลเดิม (idempotency) | ไม่สร้าง payment ซ้ำ และได้คำตอบชุดเดิม | PASS — POST ซ้ำ key เดิม → 201, retry_id=uUoEOUAZ9Fbomr same=True ไม่สร้างซ้ำ; exit 0 (08-VERIF) | [คู่มือไทย §เรียกซ้ำอย่างปลอดภัย-idempotency](th-api.md#เรียกซ้ำอย่างปลอดภัย-idempotency) |
| 4 | เรียก API โดยไม่มี scope ที่จำเป็น | ได้ error shape ตามเอกสารพร้อมสถานะ 403 | PASS — POST /v1/payments ด้วย key scope=payments:read → 403 {"type":"insufficient_scope","message":"…lacks the payments:write scope"}; exit 0 (08-VERIF) | [คู่มือไทย §ข้อผิดพลาดและอัตราการเรียก](th-api.md#ข้อผิดพลาดและอัตราการเรียก) |

---

<a id="uat-console"></a>
## 3. Operator console (dashboard)

| ขั้น | รายการ | ผลที่ควรเห็น | หลักฐาน/สถานะ | คู่มือ |
|---|---|---|---|---|
| 1 | login แล้วตรวจ Navigation/roles | เห็นเมนูและหน้าตามสิทธิ์ของ role ที่ใช้ | PASS — GET /dashboard/ → 303 → /dashboard/overview; เมนู Workspace/Connections/Administration ครบ; แสดง role "(admin)"; exit 0 (ซ้ำ 2026-12-14) | [คู่มือไทย §เมนูและบทบาท](th-console.md#เมนูและบทบาท) |
| 2 | เปิดรายการ payments แล้ว trace 1 รายการ | เห็น attempt, ledger entries, events และ webhook deliveries ครบของรายการนั้น | PASS — GET /dashboard/payments/uUoEOUAZ9Fbomr → 200: Timeline Created/Captured/Succeeded/Refund×2; Money: Amount 499.00 INR, Provider fee -9.98, Refunded -499.00; flags refunded_full; หน้า AfI9MoQPdvMGId มี "1 failing webhook deliveries" + Redeliver; exit 0 (ซ้ำ 2026-12-14) | [คู่มือไทย §ติดตาม-payment](th-console.md#ติดตาม-payment) |
| 3 | ตรวจแท็บ Apps and keys | เห็นรายการ app และ key ที่สร้างไว้ตรงตามที่ทำในพื้นที่ 1 | PASS — GET /dashboard/apps → 200 แสดง 2 apps + key (test, scopes all, last used 2026-12-12); exit 0 (ซ้ำ 2026-12-14) | [คู่มือไทย §แท็บ-apps-and-keys](th-console.md#แท็บ-apps-and-keys) |
| 4 | ตรวจ Settings and inheritance | เห็นค่าที่สืบทอดจาก org ลงมาถึง app ตามที่เอกสารอธิบาย | PASS — GET /dashboard/settings → 200 แสดง org settings + "Default: 30 minutes"; หน้า app settings แสดง Effective value + Source (org/app); exit 0 (ซ้ำ 2026-12-14) | [คู่มือไทย §สืบทอดจากองค์กร](th-settings.md#สืบทอดจากองค์กร) |

---

<a id="uat-paypage"></a>
## 4. Pay page (hosted checkout)

| ขั้น | รายการ | ผลที่ควรเห็น | หลักฐาน/สถานะ | คู่มือ |
|---|---|---|---|---|
| 1 | สร้าง payment link / hosted checkout แล้วเปิด URL ของ pay page | เปิดหน้าชำระเงินได้และแสดงยอด/สกุลเงินถูกต้อง | PASS — GET /pay/uUoEOUAZ9Fbomr?t=… → 303 → หน้า simulator แสดง "499.00" และ "INR" (เปิดบน 127.0.0.1:18081 เพราะ checkout_url ชี้ base URL เดิม https://10.252.1.8:18080 — ดู 08-VERIFICATION); exit 0 (08-VERIF) | [คู่มือไทย §เปิด checkout_url](th-checkout.md#เปิด-checkout_url) |
| 2 | จ่ายด้วย simulator ให้สำเร็จ แล้วดูการพากลับไปที่ return URL | กลับไปที่ return URL พร้อมสถานะ succeeded | PASS — POST action=succeed → 303 /return/… → 303 Location …/thanks?payment_id=uUoEOUAZ9Fbomr&status=succeeded; ยืนยันสถานะจริงด้วย GET /v1/payments/uUoEOUAZ9Fbomr → status=succeeded (ไม่ยืนยันจาก return URL); exit 0 (08-VERIF) | [คู่มือไทย §จ่ายสำเร็จและพากลับ](th-checkout.md#จ่ายสำเร็จและพากลับ) |
| 3 | ตรวจหน้า pay page บนมือถือ/ความกว้าง 360px ขั้นพื้นฐาน | ใช้งานได้ที่ 360px ไม่มีส่วนของ UI ล้นจอ | PASS — playwright viewport 360×740 เปิดหน้า simulator: scrollWidth=360=clientWidth, horizontalOverflow=false, ไม่มี element ล้นจอ, ปุ่ม Succeed/Fail/Authorize/Cancel ครบ; exit 0 (08-VERIF) | [คู่มือไทย §ตรวจบนมือถือ](th-checkout.md#ตรวจบนมือถือ) |
| 4 | ตรวจ error เมื่อ amount ผิด/ไม่ถูกต้อง | ได้ error ตามรูปแบบ API และไม่มี payment ถูกสร้าง | PASS — POST /v1/payments amount=-5 → 400 {"type":"invalid_request","message":"amount must be a positive integer in minor units"}; ณ เวลานั้น GET /v1/payments ยัง 1 รายการ (ไม่มี payment ถูกสร้าง); exit 0 (ซ้ำ 2026-12-14) | [คู่มือไทย §ข้อผิดพลาดและอัตราการเรียก](th-api.md#ข้อผิดพลาดและอัตราการเรียก) |

---

<a id="uat-simulator"></a>
## 5. Checkout simulator

| ขั้น | รายการ | ผลที่ควรเห็น | หลักฐาน/สถานะ | คู่มือ |
|---|---|---|---|---|
| 1 | เปิดหน้า simulator หลังติดตั้งบัญชี simulator แล้ว | เห็นปุ่ม simulator ตามที่ quickstart อธิบาย | PASS — GET /sim/{ref}?pa=… → 200 <title>Simulator checkout</title> มีปุ่ม succeed/fail/authorize/cancel + Pending→succeed + Late success; exit 0 (ซ้ำ 2026-12-14) | [คู่มือไทย §เปิดหน้า-simulator](th-simulator.md#เปิดหน้า-simulator) |
| 2 | กดปุ่ม **Succeed** บนหน้า simulator | payment เป็น succeeded และมี webhook `payment.succeeded` | PASS — local demo (UAT-ENV §2): action=succeed → GET /v1/payments/Y8JYYRzclxzjcc → status=succeeded; receiver example ตรวจลายเซ็นผ่านและ inbox sqlite มี evt_01m9mj0s4tem3rxk9zezwgdaxw → payment.succeeded; exit 0 (ซ้ำ 2026-12-14 + 08-VERIF) | [คู่มือไทย §กด-succeed](th-simulator.md#กด-succeed) |
| 3 | กดปุ่ม **Decline/Fail** บนหน้า simulator | attempt ล้มเหลวด้วย `failure_code` ตามที่คาด และ payment ยังชำระได้อีก | PASS — action=fail → GET /v1/payments/dJqC8LQ99c9G6U → status=failed, attempts[0].failure_code=simulated_failure; เปิด checkout ซ้ำแล้ว succeed → status=succeeded (attempt captured) — ยังชำระได้อีก; exit 0 (ซ้ำ 2026-12-14) | [คู่มือไทย §กด-fail](th-simulator.md#กด-fail) |
| 4 | ลองเคส awkward (amount ผิด/ข้อมูลขาด) ตามตาราง quickstart §9 | ผลตรงตามตาราง awkward cases ทุกแถวที่ลอง | PASS (5 จาก 5 แถวที่ลอง, ซ้ำ 2026-12-14 บน staging 18081) — 3 แถวเดิม: Authorize only → status=requires_action, attempt=pending, หน้า sim เสนอปุ่ม Capture; Cancel จาก created → status=failed, failure_code=canceled; Fail ดูแถว 5.3; **2 แถวที่เหลือรันเสร็จรอบนี้:** (1) **Pending→succeed** — `POST /v1/payments` (amount=1500+GST → 1770) → **exit 0 HTTP=201** `ejVgch3DugvRWH`; เปิด checkout → billing → `GET /sim/…` **exit 0 HTTP=200** (ปุ่ม "Pending, then succeed" hits=1); `POST /sim/… action=pending_succeed delay=5` → **exit 0 HTTP=303** Location `/return/pa_…/01M9ST6W2SD76CB5GJYG`; `GET /return/…` → **exit 0 HTTP=200**; `GET /v1/payments/ejVgch3DugvRWH` หลัง return → **exit 0** `status=processing amount_received=0`; poll ต่อ → `status=succeeded amount_received=1770 attempts=[('captured', None)]`; server.log `"time":"2026-12-14T15:20:25…","msg":"connector http response",…,"url":"http://127.0.0.1:18081/hooks/pa_…","status":200`; VERDICT PASS verdict_exit=0 (log `/tmp/awkward2/case-pending-succeed.log`); (2) **Late success after expiry** — ตั้ง app setting ชั่วคราว `payment_ttl=10`/`attempt_ttl=5` (POST settings → 303, **คืนค่า reset → 303 แล้ว (30/15 minutes เหมือนเดิม)**); `POST /v1/payments` → **exit 0 HTTP=201** `Wq2DSlRk0Krd4S` `expires_at=2026-12-14T08:36:29Z`; เปิด checkout → billing → `GET /sim/…` **exit 0 HTTP=200** (ปุ่ม "Late success after expiry" hits=1); poll `GET /v1/payments/Wq2DSlRk0Krd4S` ทุก 30s → `created` → `requires_action` → **poll#22 (+660s) `status=expired` flags=[]**; `POST /sim/… action=late_succeed delay=5` → **exit 0 HTTP=303** Location `/return/pa_…/01M9STJ4A13TTKYBW0F5`; `GET /return/…` → **exit 0 HTTP=200** `after-return: status=expired`; poll ต่อ → **+10s `status=succeeded flags=['late_success'] amount_received=1770 attempts=[('captured', None)]`** (success ย้อนหลังถูก flag แทนซ่อน — ตรงตาราง quickstart §9); server.log `POST http://127.0.0.1:18081/hooks/pa_… status=200`; VERDICT PASS verdict_exit=0 (log `/tmp/awkward2/case-late-success.out`) | [คู่มือไทย §เคส-awkward](th-simulator.md#เคส-awkward) |

---

<a id="uat-webhooks"></a>
## 6. Webhooks (outbound + inbound)

| ขั้น | รายการ | ผลที่ควรเห็น | หลักฐาน/สถานะ | คู่มือ |
|---|---|---|---|---|
| 1 | **outbound** — ลงทะเบียน endpoint แล้วส่ง event ที่ลงชื่อ Standard Webhooks ให้ receiver | receiver ตรวจ signature ผ่านและรับ event ได้ | **นโยบาย (owner-accepted 2026-12-14, gap `outbound-webhook-ssrf-staging`): outbound วัดบน local demo (UAT-ENV §2) เท่านั้น — บน staging คง SSRF guard บล็อก loopback ไว้โดยเจ้าของยอมรับ**; `XPAY_ALLOW_PRIVATE_WEBHOOKS`/`PAYMUX_ALLOW_PRIVATE_WEBHOOKS` เป็น flag ด้านความปลอดภัยที่เจ้าของต้องยืนยันก่อนเปิด (ยังไม่เปิด — ไม่พบบันทึกการยืนยันเปิดใน .planning) — ตรวจสถานะจริง 2026-12-14: `grep -n XPAY_ALLOW_PRIVATE_WEBHOOKS deploy/staging.env` → **exit 1** ไม่พบคีย์ (ไฟล์ gitignored `.gitignore:7` — ไม่ถูกแก้ในงานนี้); `ps -p 19499 -o command= -E` (hub `paymux` ที่ 18081) → exit 0 ไม่มีคีย์ `ALLOW_PRIVATE` และ `PAYMUX_ENV_FILE=/dev/null` (hub 18081 ไม่อ่าน `deploy/staging.env` — ไฟล์นี้ป้อน compose stack ที่ 18082); `sqlite3 "file:/Users/xpop/.local/share/xpay-thai-uat/paymux.db?mode=ro" "SELECT count(*) FROM webhook_deliveries WHERE last_error LIKE '%private address%'"` → **69/69 แถว** `last_error=webhook target resolves to a private address (127.0.0.1)` (sqlite exit 0 — guard ทำงานจริงบน 18081); `curl -fsS http://127.0.0.1:18081/healthz` → `{"status":"ok"}` exit 0; **ผลวัดบน local demo (08-VERIF คงเดิม):** ลงทะเบียน endpoint → สร้าง payment → `webhook_deliveries status=delivered last_status=204`; receiver `examples/webhook-receiver/receiver.py` ตรวจ HMAC-SHA256 ผ่านและ inbox มี `evt_01m9mhwmphfwns4yg4jtznrmcz` → `payment.created`; exit 0 | [คู่มือไทย §ลงทะเบียน-endpoint](th-webhooks.md#ลงทะเบียน-endpoint) |
| 2 | **outbound** — ส่งซ้ำ (retry/replay) event เดิมไปที่ receiver | receiver ไม่ทำ side effect ซ้ำ (idempotent) | PASS — POST event เดิม (webhook-id เดิม) 2 ครั้ง → 204 ทั้งคู่ inbox count=1; tampered body → 400; hub Redeliver (POST …/webhooks/replay) → delivery attempts=2 แต่ inbox ยัง 1 (ไม่มี side effect ซ้ำ); exit 0 (08-VERIF) | [คู่มือไทย §รับซ้ำอย่างปลอดภัย](th-webhooks.md#รับซ้ำอย่างปลอดภัย) |
| 3 | **inbound** — webhook จาก provider (mode simulator) เข้า `POST /hooks/{provider_account_id}` | payment ถูกอัปเดตตาม event ที่รับเข้า | PASS — POST /hooks/pa_01m9mgsxmdfdrtnzcfvk7hayjx ลายเซ็น X-Simulator-Signature ถูกต้อง → 200; GET /v1/payments/CZfvajZC8bfoLp ก่อน=created หลัง=succeeded (attempt captured sim_pay_1019180c5d53f16c); หมายเหตุ: webhook อัตโนมัติจาก simulator ล้ม (TLS base URL) — ดู 08-VERIFICATION; exit 0 (08-VERIF) | [คู่มือไทย §webhook-เข้าจากผู้ให้บริการ](th-webhooks.md#webhook-เข้าจากผู้ให้บริการ) |
| 4 | **inbound** — ส่ง webhook ที่ signature ไม่ถูกต้องเข้ามา | ถูกปฏิเสธ และไม่มีการแก้ไข state ของ payment | PASS — POST /hooks/… signature=deadbeef… → 401 "invalid signature"; log "inbound: webhook failed verification"; GET /v1/payments/UFEXQsGGc4DzZQ ยัง status=created attempts=0; exit 0 (08-VERIF) | [คู่มือไทย §ยืนยันลายเซ็น](th-webhooks.md#ยืนยันลายเซ็น) |

---

<a id="uat-refunds"></a>
## 7. Refunds

| ขั้น | รายการ | ผลที่ควรเห็น | หลักฐาน/สถานะ | คู่มือ |
|---|---|---|---|---|
| 1 | สร้าง payment สำเร็จด้วย test mode/simulator แล้วเรียก `POST /v1/payments/{id}/refund` (ยอดเต็ม) | refund สำเร็จ และ payment สถานะเป็น refunded | PASS — POST /v1/payments/uUoEOUAZ9Fbomr/refunds amount=39900 → 201; GET /v1/refunds/ref_01m9mh613memctpat8ts6g8kdt → status=succeeded; GET payment → amount_refunded=49900/49900, flags=[refunded_full], หน้า dashboard แสดง badge "refunded" (API status ยัง "succeeded" — บันทึกตามจริง); exit 0 (08-VERIF) | [คู่มือไทย §คืนเงินเต็มจำนวน](th-refunds.md#คืนเงินเต็มจำนวน) |
| 2 | ขอ refund บางส่วน (partial) แล้วตรวจ payment amount/ledger | ยอด refund บางส่วนถูกบันทึกลง ledger และยอดคงเหลือของ payment สะท้อนถูกต้อง | PASS — POST refunds amount=10000 → 201 ref_01m9mh4s0xf4rv0t4qvmxcrhqw; GET payment → amount_refunded=10000; trace ledger มี Refund -100.00 INR + Money section; exit 0 (08-VERIF) | [คู่มือไทย §คืนเงินบางส่วน](th-refunds.md#คืนเงินบางส่วน) |
| 3 | ขอ refund เกินยอดที่จ่าย (test mode/simulator) | ถูกปฏิเสธด้วย error ที่คาด และไม่มี refund ถูกสร้าง | PASS — POST refunds amount=999999 → 409 {"type":"refund_amount_exceeds_balance","message":"…exceeds the refundable balance of 39900"}; exit 0 (08-VERIF) | [คู่มือไทย §ข้อผิดพลาดการคืนเงิน](th-refunds.md#ข้อผิดพลาดการคืนเงิน) |
| 4 | ตรวจสถานะ payment หลัง refund ผ่าน trace | สถานะ/ยอดคงเหลือของ payment เปลี่ยนตามที่คาด และ trace แสดง refund ครบ | PASS — GET /dashboard/payments/uUoEOUAZ9Fbomr → 200: Refund 100.00 (Succeeded) + Refund 399.00 (Succeeded) + ledger Refunded -499.00 + flag refunded_full; exit 0 (ซ้ำ 2026-12-14) | [คู่มือไทย §ตรวจผลผ่าน-trace](th-refunds.md#ตรวจผลผ่าน-trace) |
| 5 | ขอ refund กับ payment ที่ยังไม่ captured | ถูกปฏิเสธด้วย error ที่คาด และไม่มีการเคลื่อนไหวเงิน | PASS — POST /v1/payments/UFEXQsGGc4DzZQ/refunds amount=1000 (status=created) → 409 {"type":"not_refundable","message":"the payment has no succeeded attempt to refund"}; exit 0 (08-VERIF) | [คู่มือไทย §ข้อผิดพลาดการคืนเงิน](th-refunds.md#ข้อผิดพลาดการคืนเงิน) |

---

<a id="uat-apps-keys"></a>
## 8. Apps / API keys

| ขั้น | รายการ | ผลที่ควรเห็น | หลักฐาน/สถานะ | คู่มือ |
|---|---|---|---|---|
| 1 | สร้าง app ใหม่จากแท็บ Apps and keys | สร้าง app สำเร็จ และเห็น app ในรายการ | PASS — POST /dashboard/apps → 303 app_01m9mj209jfasbq4z3h9rqbgqc (หน้า apps แสดง 2 รายการ); exit 0 (ซ้ำ 2026-12-14) | [คู่มือไทย §สร้างแอป](th-apps.md#สร้างแอป) |
| 2 | สร้าง API key ของ app นั้น แล้วใช้เรียก `/v1` ด้วย Bearer | เรียก API สำเร็จและได้คำตอบตามรูปแบบเอกสาร | PASS — POST …/keys mode=test → 200 แสดง key; GET /v1/payments ด้วย key นั้น → 200 ได้รายการ payments ของ app; exit 0 (ซ้ำ 2026-12-14) | [คู่มือไทย §สร้างคีย์](th-apps.md#สร้างคีย์) |
| 3 | revoke key แล้วเรียก `/v1` ด้วย key เดิมทันที | ถูกปฏิเสธทันที (401/403) ตามที่คาด | PASS — POST …/keys/key_01m9mj2w4bec8b0499q43tnbdc/revoke → 303; ตามด้วย GET /v1/payments → 401 {"type":"authentication_error","message":"invalid API key"} (key ที่ยัง active → 200); exit 0 (08-VERIF) | [คู่มือไทย §เพิกถอนคีย์](th-apps.md#เพิกถอนคีย์) |
| 4 | ตรวจ scopes ของ key ที่สร้าง | key มี scope ตรงตามที่เลือก และเรียกเกิน scope ไม่ได้ | PASS — key scope=payments:read: POST /v1/payments → 403 insufficient_scope; GET /v1/payments → 200 (scope ตรงตามที่เลือก เรียกเกิน scope ไม่ได้); exit 0 (08-VERIF) | [คู่มือไทย §ขอบเขตของคีย์-scopes](th-apps.md#ขอบเขตของคีย์-scopes) |
| 5 | ใช้ key ของ app หนึ่งเรียกทรัพยากรของ app อื่น (ข้าม app) | ไม่เห็น/ไม่ถูกต้อง — ถูกปฏิเสธตามขอบเขต org/app | PASS — key ของ app2 GET /v1/payments → 200 count=0 ขณะที่ key app1 → 200 count=5 — ไม่เห็น payments ของ app อื่น (ขอบเขต org/app); exit 0 (ซ้ำ 2026-12-14) | [คู่มือไทย §แยกข้อมูลระหว่างแอป](th-apps.md#แยกข้อมูลระหว่างแอป) |

---

<a id="uat-providers-routing"></a>
## 9. Providers / routing

| ขั้น | รายการ | ผลที่ควรเห็น | หลักฐาน/สถานะ | คู่มือ |
|---|---|---|---|---|
| 1 | เพิ่ม provider account ชนิด test mode/simulator แล้วเชื่อมกับ app | บัญชีถูกสร้างใน test mode และพร้อมใช้โดยไม่ตั้งค่าเพิ่ม | PASS — ดูแถว 1.4: pa_01m9mgsxmdfdrtnzcfvk7hayjx mode=test เชื่อม app_01m9mgnjc3edk9he3gavdcmen1; exit 0 (ซ้ำ 2026-12-14) | [คู่มือไทย §เพิ่มบัญชีผู้ให้บริการ](th-providers.md#เพิ่มบัญชีผู้ให้บริการ) |
| 2 | ตรวจหน้า capability matrix ของ connectors | เห็น capabilities แต่ละตัวตรงกับที่ connector declare | PASS — go run ./scripts/capmatrix -check → exit 0 (matrix ตรงกับที่ connector declare; พิมพ์ matrix ด้วย go run ./scripts/capmatrix → "# Connector capabilities") | [คู่มือไทย §ตรวจ-capability-matrix](th-providers.md#ตรวจ-capability-matrix) |
| 3 | ตั้ง routing rule (test mode/simulator) แล้วสร้าง payment | payment เลือก route ตาม rule ที่คาด | PASS — POST /dashboard/settings/routing (INR rule targets=account:pa_01m9mgsxmdfdrtnzcfvk7hayjx, razorpay, zoho, payu) → 303; สร้าง payment INR → attempt provider=simulator (uqAsNMjO9tj7A3); exit 0 (08-VERIF) | [คู่มือไทย §ตั้ง-routing-rule](th-providers.md#ตั้ง-routing-rule) |
| 4 | ปิด route ที่ payment จะใช้ แล้วสร้าง payment ใหม่ | ได้ `ErrNoRoute` หรือข้อความ error ที่คาด และไม่มี payment ค้างครึ่งทาง | PASS (ใช้ action=Reject ของ rule INR) — POST routing action=reject message="INR payments are not available right now." → 303; POST /v1/payments INR → 422 {"type":"currency_not_accepted","message":"INR payments are not available right now."} + payments count 7→7 (ไม่มี payment ค้างครึ่งทาง); exit 0 (08-VERIF) | [คู่มือไทย §ปฏิเสธเส้นทาง](th-providers.md#ปฏิเสธเส้นทาง) |
| 5 | จำลอง primary route ล้มเหลว (simulator) แล้วดู fallback | fallback route ถูกเลือกอัตโนมัติและ payment ดำเนินต่อได้ | PASS (primary ไม่มีบัญชี ไม่ใช่ fail กลางทาง — บันทึกตามจริง) — rule targets=razorpay, account:pa_… → สร้าง payment → attempt provider=simulator (fallback ถูกเลือกอัตโนมัติ); คืนค่า rule เดิมแล้ว (route → razorpay, zoho, payu); exit 0 (08-VERIF) | [คู่มือไทย §fallback](th-providers.md#fallback) |

---

<a id="uat-settings"></a>
## 10. Settings

| ขั้น | รายการ | ผลที่ควรเห็น | หลักฐาน/สถานะ | คู่มือ |
|---|---|---|---|---|
| 1 | เปลี่ยน org settings แล้วตรวจผลกับ app ลูก | ค่าใหม่สืบทอดไปยัง app ที่ไม่ได้ override | PASS — POST /dashboard/settings/payment_ttl value=45 → 303; หน้า app1 settings → Effective 45 minutes Source=org (app ที่ไม่ override สืบทอดค่าใหม่); exit 0 (ซ้ำ 2026-12-14) | [คู่มือไทย §สืบทอดจากองค์กร](th-settings.md#สืบทอดจากองค์กร) |
| 2 | ตั้งค่า override ระดับ app แล้วตรวจ inheritance | ค่าของ app ทับค่า org เฉพาะที่ override ที่เหลือยังสืบทอด | PASS — POST …/apps/app_01m9mj209jfasbq4z3h9rqbgqc/settings/payment_ttl value=60 → 303; app2 → 60 minutes Source=app; app1 ยัง 45 minutes Source=org (ค่า org ทับเฉพาะที่ override); exit 0 (ซ้ำ 2026-12-14) | [คู่มือไทย §override-ระดับแอป](th-settings.md#override-ระดับแอป) |
| 3 | ตั้งค่าที่เกี่ยวกับ webhook/ops แล้วตรวจผล | การตั้งค่ามีผลกับพฤติกรรมจริง (เช่น การส่ง/ปลายทาง) ตามที่คาด | PASS — โค้ดส่งค่าเข้า outbound แล้ว: `pkg/hub/xpay.go` มี `retrySchedule(set)` (อ่าน setting `webhook_retry_schedule` หน่วยวินาที) ส่งเป็น `outbound.Options.RetrySchedule` → `grep -c RetrySchedule pkg/hub/xpay.go` → **2, exit 0**; พฤติกรรม retry รันจริง `go test ./pkg/hub/ -run TestWebhookRetryScheduleWiredFromSetting -count=1 -v` → **exit 0** — ไม่เคยตั้ง → schedule = built-in default `[0s 1m 5m 30m 2h 6h 12h 24h 24h]`; ตั้ง `[0,1,2]` วินาที → schedule `[0s 1s 2s]`; attempt 1 ล้มที่ 08:00:00 → attempt 2 จอง 08:00:01 (**+1s**) → attempt 3 จอง 08:00:03 (**+2s**) → `status=failed attempts=3` ไม่มี attempt 4 (sqlite temp จริง; postgres SKIP เพราะไม่มี `XPAY_TEST_POSTGRES_URL`); gate ผ่าน `go build ./...` → **exit 0** และ `go test ./internal/outbound/ ./pkg/hub/ -count=1` → **exit 0** (`ok … internal/outbound 11.468s`, `ok … pkg/hub 30.426s`) — ยังไม่ได้รันบน instance staging (binary เดิมยังไม่ถูก build ใหม่) | [คู่มือไทย §ตั้งค่า-webhook-และ-ops](th-settings.md#ตั้งค่า-webhook-และ-ops) |
| 4 | เปลี่ยนค่าหนึ่งแล้วเปลี่ยนกลับเป็นค่าเดิม | ค่ากลับเป็นค่าเดิมถูกต้องทุกฟิลด์ที่แตะ | PASS — payment_ttl 30 → 45 → 30 (POST → 303 ทุกครั้ง); หลัง revert: app1=30/org, app2=60/app (override ไม่กระทบ) — ค่ากลับถูกต้องทุกฟิลด์ที่แตะ; exit 0 (ซ้ำ 2026-12-14) | [คู่มือไทย §ค่าเริ่มต้นและการย้อนกลับ](th-settings.md#ค่าเริ่มต้นและการย้อนกลับ) |
| 5 | ตรวจค่าเริ่มต้น (default) เมื่อไม่เคยตั้งค่านั้น | ค่าตรงตามค่าเริ่มต้นที่เอกสารกำหนด | PASS — หน้า settings แสดง "Default: …" ทุกค่า (payment_ttl "Default: 30 minutes", attempt_ttl "Default: 15 minutes", webhook_retry_schedule "Default: 0, 60, 300, … seconds") — ค่าที่ไม่เคยตั้ง = default ตามที่เอกสารกำหนด; exit 0 (ซ้ำ 2026-12-14) | [คู่มือไทย §ค่าเริ่มต้นและการย้อนกลับ](th-settings.md#ค่าเริ่มต้นและการย้อนกลับ) |

---

<a id="uat-phase9-pointers"></a>
## 11. Phase 9 results — Extended modules (UAT-07..10)

ทุกแถวรันจริงวันที่ 2026-12-12 บน staging `http://127.0.0.1:18081` (test mode + connector Simulator เท่านั้น) และ local demo ตาม [UAT-ENV.md](UAT-ENV.md) §2 ที่ระบุไว้ในแถว — มีคำสั่งจริง + exit จริง + output จริงในช่องเดียวกัน; แถวที่ข้าม/ยังไม่ครบมีเหตุผลตรง ๆ

### 11.1 SDK/examples (UAT-07)

| ขั้น | รายการ | ผลที่ควรเห็น | หลักฐาน/สถานะ | คู่มือ |
|---|---|---|---|---|
| 1.1 | Go SDK: vet + race tests | ผ่านทุก test exit 0 | PASS — `cd sdk/go && go vet ./... && go test -count=1 -race ./...` → **exit 0** `ok github.com/xpopit/xpay/sdk/go 1.954s` | [คู่มือไทย §sdk-และตัวอย่าง](th-modules.md#sdk-และตัวอย่าง) |
| 1.2 | JS SDK: install + typecheck + test + build | ผ่านทุกขั้น exit 0 | PASS — `bun install --cwd sdk/js --frozen-lockfile && bun run --cwd sdk/js typecheck && bun run --cwd sdk/js test && bun run --cwd sdk/js build` → **exit 0**: typecheck tsc --noEmit ผ่าน, `bun test` **16 pass / 0 fail** (test/checkout.test.ts + test/client.test.ts), build ออก index.js 7.21 KB + xpay-checkout.js + xpay-checkout.global.js | [คู่มือไทย §sdk-และตัวอย่าง](th-modules.md#sdk-และตัวอย่าง) |
| 1.3 | examples/api-client: unit test + รันจริงกับ hub | test ผ่าน + สร้าง payment ได้ | PASS — `go test -count=1 ./examples/api-client/...` → **exit 0** `ok … 2.487s`; รันจริง `XPAY_URL=http://127.0.0.1:18081 XPAY_API_KEY=… XPAY_IDEMPOTENCY_KEY=p9-apiclient-… go run ./examples/api-client` → **exit 0** `Created payment: cExAw5vboLR3b3` | [คู่มือไทย §sdk-และตัวอย่าง](th-modules.md#sdk-และตัวอย่าง) |
| 1.4 | examples/payment-tester: ชุด scenario ครบ | ทุก scenario ผ่าน exit 0 | PASS — ใน worktree `/Volumes/M2_1TB/xdev/xPay-payment-tester`: `cd examples/payment-tester && bash uat/run.sh` → **EXIT=0** — `results written to uat/results.json (9 pass, 0 fail)`; UAT-00 bootstrap → UAT-08 reconciliation ผ่านครบ (log `/tmp/p9-pt-run.log`) | [คู่มือไทย §sdk-และตัวอย่าง](th-modules.md#sdk-และตัวอย่าง) |
| 1.5 | webhook receivers — test suites (Go/JS/Python) | ผ่านทั้ง 3 ตัว exit 0 | PASS — `python3 -m unittest discover -s examples/webhook-receiver -p 'test_*.py'` → **PY_EXIT=0** (`Ran 4 tests … OK`); `node --test examples/webhook-receiver-js/receiver.test.mjs` → **NODE_EXIT=0** (4 pass 0 fail); `go test -count=1 ./examples/webhook-receiver-go/...` → **exit 0** `ok … 0.521s` | [คู่มือไทย §sdk-และตัวอย่าง](th-modules.md#sdk-และตัวอย่าง) |
| 1.6 | webhook receivers — รับ signed delivery จริง (local demo, UAT-ENV §2) | แต่ละตัวตรวจลายเซ็นผ่านและเก็บ inbox | PASS — บน local demo (endpoint → `http://127.0.0.1:9000/`, `XPAY_ALLOW_PRIVATE_WEBHOOKS=true`): **Python** `receiver.py` → inbox sqlite `webhook-inbox.db` **count=2** (`payment.created` + `payment.succeeded`); **Go** `webhook-receiver-go` → inbox dir **2 ไฟล์** evt_…created+succeeded; **JS** `receiver.mjs` → `listening 127.0.0.1:9000` + inbox **2 ไฟล์** created+succeeded — ทุกตัวรันสลับกันบนพอร์ต 9000 ด้วย secret ของ endpoint เดียวกัน; exit 0 (09-VERIF) | [คู่มือไทย §sdk-และตัวอย่าง](th-modules.md#sdk-และตัวอย่าง) |

### 11.2 Connectors (UAT-08) — ทุกตัวใน capability matrix + แถวข้ามพร้อมเหตุผล

| ขั้น | รายการ | ผลที่ควรเห็น | หลักฐาน/สถานะ | คู่มือ |
|---|---|---|---|---|
| 2.0 | capability matrix ตรงกับที่ connector declare | check ผ่าน exit 0 | PASS — `go run ./scripts/capmatrix -check` → **exit 0**; ชุด test ทุกตัว `go test -count=1 ./connectors/...` → **exit 0** (connectors 0.505s, cashfree 0.528s, paddle 0.534s, payu 0.542s, razorpay 1.000s, remote 1.286s, **simulator 4.440s**, stripe 0.431s, whop 0.400s, zoho 0.380s — ทุก `ok`) | [คู่มือไทย §connector-และ-capability-matrix](th-modules.md#connector-และ-capability-matrix) |
| 2.1 | **simulator** — รัน live เสมอ | payment/refund/dispute/payout ผ่านจริง | PASS — staging: payment `iAAVWTZWoYcwKt` attempt `provider=simulator` status=captured → succeeded; local demo: `TxD24avuOQFdEy`/`VknpAXmbgE11N8`/`kj5o1dANKv2aTG`/`JJzVFEBpmYZLo9` ทุกใบ attempt=simulator + webhook ถึง receiver; payout `po_01m9mqxj85ewk8ngqgsn5h7b8z` → succeeded; dispute simulate ผ่าน; exit 0 (ซ้ำ 2026-12-14 + 09-VERIF) | [คู่มือไทย §connector-และ-capability-matrix](th-modules.md#connector-และ-capability-matrix) |
| 2.2 | **cashfree** | sandbox ถ้ามี; ไม่มีก็ข้ามพร้อมเหตุผล | SKIPPED (live) + ผ่าน (tests) — `go test -count=1 ./connectors/cashfree` **exit 0**; ไม่มี sandbox credentials ใน environment นี้: หน้า providers ของ staging มี account เดียวคือ simulator (`GET /dashboard/providers` → 200, 1 แถว `pa_01m9mgsxmdfdrtnzcfvk7hayjx`) และนับ key `STRIPE_/RAZORPAY_/CASHFREE_/PAYU_/PADDLE_/ZOHO_/WHOP_` ใน env ของ process staging = **0** — รอบ UAT นี้เป็น test mode + Simulator เท่านั้นตาม [UAT-ENV](UAT-ENV.md) | [คู่มือไทย §connector-และ-capability-matrix](th-modules.md#connector-และ-capability-matrix) |
| 2.3 | **paddle** | 〃 | SKIPPED (live) + PASS (tests `ok … 0.534s`) — เหตุผลเดียวกับแถว 2.2 (ไม่มี sandbox credentials); tests exit 0 (09-VERIF) | [คู่มือไทย §connector-และ-capability-matrix](th-modules.md#connector-และ-capability-matrix) |
| 2.4 | **payu** | 〃 | SKIPPED (live) + PASS (tests `ok … 0.542s`) — เหตุผลเดียวกับแถว 2.2; tests exit 0 (09-VERIF) | [คู่มือไทย §connector-และ-capability-matrix](th-modules.md#connector-และ-capability-matrix) |
| 2.5 | **razorpay** | 〃 | SKIPPED (live) + PASS (tests `ok … 1.000s`) — เหตุผลเดียวกับแถว 2.2; tests exit 0 (09-VERIF) | [คู่มือไทย §connector-และ-capability-matrix](th-modules.md#connector-และ-capability-matrix) |
| 2.6 | **stripe** | 〃 | SKIPPED (live) + PASS (tests `ok … 0.431s`) — เหตุผลเดียวกับแถว 2.2; tests exit 0 (09-VERIF) | [คู่มือไทย §connector-และ-capability-matrix](th-modules.md#connector-และ-capability-matrix) |
| 2.7 | **whop** | 〃 | SKIPPED (live) + PASS (tests `ok … 0.400s`) — เหตุผลเดียวกับแถว 2.2; tests exit 0 (09-VERIF) | [คู่มือไทย §connector-และ-capability-matrix](th-modules.md#connector-และ-capability-matrix) |
| 2.8 | **zoho** | 〃 | SKIPPED (live) + PASS (tests `ok … 0.380s`) — เหตุผลเดียวกับแถว 2.2; tests exit 0 (09-VERIF) | [คู่มือไทย §connector-และ-capability-matrix](th-modules.md#connector-และ-capability-matrix) |
| 2.9 | **remote** (Path 2) | รันตัวอย่างได้ถ้ามี service | PASS (tests/example) + SKIPPED (live) — `go test -count=1 ./connectors/remote` **exit 0** (`ok … 1.286s`); `go test -count=1 ./examples/remote-connector` **exit 0** (`ok … 0.535s`); ไม่มี remote service ปลายทางตั้งค่าไว้ใน environment นี้จึงไม่รัน live | [คู่มือไทย §connector-และ-capability-matrix](th-modules.md#connector-และ-capability-matrix) |
| 2.10 | **promptpay** (มีเฉพาะใน build staging) | 〃 | SKIPPED — พบใน dropdown ของ staging (`connector=promptpay` จากหน้า providers) แต่ไม่มีใน `connectors/` ของ repo หลักและไม่อยู่ใน capability matrix (มีเฉพาะใน build paymux-thai ที่ห้ามแตะ) + ไม่มี credentials — จึงไม่รัน | [คู่มือไทย §connector-และ-capability-matrix](th-modules.md#connector-และ-capability-matrix) |

### 11.3 Subscriptions (UAT-09)

| ขั้น | รายการ | ผลที่ควรเห็น | หลักฐาน/สถานะ | คู่มือ |
|---|---|---|---|---|
| 3.1 | สร้าง subscription (test mode/simulator) | ได้ `incomplete` + `checkout_url` | PASS — `POST /v1/subscriptions` (amount 49900 INR, interval month, `allowed_connectors:["simulator"]`, Idempotency-Key) → **201** `sub_01m9mq6ym4fwhave2x5bht24fy` status=`incomplete` billing_mode=`provider_managed` + `checkout_url` — ก่อนหน้านั้น **422 `no_route`** จนแก้ 2 อย่าง: เพิ่ม purpose `subscription` บนบัญชี simulator และใส่ `account:pa_01m9mgsxmdfdrtnzcfvk7hayjx` ใน rule INR (คืน rule เดิมแล้วตอนจบ — ดู 09-VERIFICATION); exit 0 (09-VERIF) | [คู่มือไทย §subscription](th-modules.md#subscription) |
| 3.2 | customer authorize ผ่าน checkout → active | สถานะเป็น `active` | PASS — `GET /s/…?t=…` → **303** หน้า `Simulator checkout` → `POST action=succeed` → **303** `/return/…` → **303** `…sub-thanks?subscription_id=…&status=active`; ยืนยันด้วย `GET /v1/subscriptions/sub_…` → **200 `status=active`**; exit 0 (09-VERIF) | [คู่มือไทย §subscription](th-modules.md#subscription) |
| 3.3 | renewal (lifecycle event) → payment + invoice | renewals_done เพิ่ม มี payment/invoice ใหม่ | PASS (ด้วย reconciliation — auto-webhook ของ simulator ล้มบน staging ดูข้อสังเกต) — `POST /dashboard/subscriptions/{id}/simulate-renewal` → **200** "Renewal simulated…" แต่ `renewals_done` ยัง 0 หลัง 60s (webhook `transport` error ใน log); ตามด้วย `POST /dashboard/reconciliation/run` → **200** → `GET /v1/subscriptions/{id}` → **`renewals_done=2`**, payment `ExXVBFizXLohJT` + `TNJ8FthTPTdc9U` status=succeeded kind=`renewal`, และ `GET /v1/invoices?payment_id=…` → **200** `inv_01m9mqyhpxfphsfpe9nebbz2wx` + `inv_01m9mqyhnmeyk9dqc8ayeq9ya0`; exit 0 (09-VERIF) | [คู่มือไทย §subscription](th-modules.md#subscription) |
| 3.4 | cancel subscription | สถานะเป็น `canceled` | PASS — `POST /v1/subscriptions/sub_…/cancel` (Idempotency-Key) → **200** `status=canceled`, `canceled_at=2026-12-12T09:04:58Z`; `GET` ยืนยัน `status=canceled`; exit 0 (09-VERIF) | [คู่มือไทย §subscription](th-modules.md#subscription) |

### 11.4 Disputes (UAT-09)

| ขั้น | รายการ | ผลที่ควรเห็น | หลักฐาน/สถานะ | คู่มือ |
|---|---|---|---|---|
| 4.1 | simulate dispute บน payment ที่ captured (test mode/simulator) | dispute ปรากฏในหน้า Disputes | PASS — **ซ้ำ 2026-12-14 หลังชี้ base URL ของ staging hub ไป `http://127.0.0.1:18081`** (เปิด/จ่ายผ่านบน 18081 ตรง ๆ ไม่ต้องสลับ port): สร้าง payment ใหม่ `POST /v1/payments` (test mode + simulator, ส่ง amount=777 minor + ภาษี → 917 = 9.17 INR) → **201** `efb7EZDHKcd0FC` (`checkout_url` ขึ้นต้น `http://127.0.0.1:18081`); เปิด `checkout_url` → billing **200** → POST → **303** → หน้า `Simulator checkout` **200** → `POST action=authorize` / `capture` → **303**/**303** → `GET /v1/payments/efb7EZDHKcd0FC` → `status=succeeded` (exit 0); `POST /dashboard/payments/efb7EZDHKcd0FC/simulate-dispute` (reason=product_not_received) → **200** "Dispute simulated…" → **ไม่ต้องส่ง webhook เอง**: server.log บันทึก `POST http://127.0.0.1:18081/hooks/pa_… → status 200` (06:39:16) → หน้า `/dashboard/disputes` แสดง `dsp_01m9rwcs53f0ka4tsyqtdvxvgk` needs_response 9.17 INR; **แถว negative ซ้ำ**: signature=deadbeef → **401 "invalid signature"** (exit 0); รอบ 09-VERIF เดิม auto-webhook ล้มที่ base URL เก่า (`10.252.1.8:18080`) ต้องส่งเอง — แก้แล้ว; artifacts `/tmp/sb-url-18081/` (`final-evidence.txt`), log `/Users/xpop/.local/share/xpay-thai-uat/server.log` | [คู่มือไทย §dispute](th-modules.md#dispute) |
| 4.2 | respond ด้วย evidence → under_review → won | status เปลี่ยนตาม lifecycle + ledger | PASS — **ซ้ำ 2026-12-14 (บน 18081 ตรง ๆ ไม่สลับ port ไม่ส่ง webhook เอง)**: `POST /dashboard/disputes/dsp_01m9rwcs53f0ka4tsyqtdvxvgk/evidence` (multipart `notes` + `type_1=shipping_proof` + `file_1` + `csrf`) → **303** → หน้า dispute เป็น `under_review`; simulator ตัดสินอัตโนมัติหลัง ~10s → server.log auto-webhook `POST http://127.0.0.1:18081/hooks/pa_… → 200` (06:41:18 `dispute.under_review`, 06:41:28 `dispute.won` — ไม่มี manual webhook) → หน้า dispute เป็น **`won`**; trace `GET /dashboard/payments/efb7EZDHKcd0FC` → **200** มี ledger `Dispute hold -9.17 INR` (06:39:17) + `Dispute release 9.17 INR` (06:41:29); exit 0 — artifacts `/tmp/sb-url-18081/` (`final-evidence.txt`), log `/Users/xpop/.local/share/xpay-thai-uat/server.log` | [คู่มือไทย §dispute](th-modules.md#dispute) |
| 4.3 | accept dispute (เคสที่ 2) | ได้ dispute ใหม่แล้ว accept → (simulator ยอมความ → `lost`) | PASS — payment `uXxQOcZnBRwYVB` succeeded → simulate-dispute → `sim_dsp_c663df6e0e24f70a` → webhook → `dsp_01m9mqv9cmf60sxzbsp035r7gh` (needs_response) → `POST /dashboard/disputes/{id}/accept` → **200** → หน้า dispute เป็น **`lost`** (simulator `AcceptDispute` ยอมความ → `connectors/simulator/disputes.go:137` emit `dispute.lost`; audit action `dispute.accept` ถูกบันทึกจริง; หลักฐาน `/tmp/p9-dispute2-accept.html` มี `status-lost">lost`) — **แก้หลักฐาน 2026-12-13** (เดิมเขียนผิดว่า `accepted`); exit 0 (09-VERIF) | [คู่มือไทย §dispute](th-modules.md#dispute) |

### 11.5 Invoices / credit notes (UAT-09)

| ขั้น | รายการ | ผลที่ควรเห็น | หลักฐาน/สถานะ | คู่มือ |
|---|---|---|---|---|
| 5.1 | เปิดการออก invoice (tax entity + app tax profile) | ตั้งค่าสำเร็จ | PASS — `POST /dashboard/tax-entities` (legal_name + address + GSTIN คำนวณ checksum ผ่าน `tax.ValidGSTIN`) → **200** `te_01m9mpewmsfpd83je1jy59j2n0`; `POST /dashboard/apps/{id}/tax` (`issue_invoices=on`, gst_rate=18, tax_entity_id) ทั้ง 2 apps → **200**; exit 0 (ซ้ำ 2026-12-14) | [คู่มือไทย §invoice-และ-credit-note](th-modules.md#invoice-และ-credit-note) |
| 5.2 | payment สำเร็จ → invoice ออก + PDF ได้ | มี invoice + PDF เปิดได้ | PASS — payment `iAAVWTZWoYcwKt` succeeded → `GET /v1/invoices?payment_id=iAAVWTZWoYcwKt` → **200** `inv_01m9mps2tcfera3whq4vwwzmvb` number `TEST/2627/000001` total=77700 (IGST 18%) `pdf_ready=true`; `GET /v1/invoices/{id}/pdf` → **200 `application/pdf` 27,349 bytes (1 หน้า)**; หน้า dashboard `GET /dashboard/invoices/{id}` → **200** แสดงเลขที่เดียวกัน; exit 0 (09-VERIF) | [คู่มือไทย §invoice-และ-credit-note](th-modules.md#invoice-และ-credit-note) |
| 5.3 | credit note จาก dispute | credit note ออก + link กับ invoice/dispute + PDF ได้ | PASS — `POST /dashboard/disputes/dsp_01m9mqv9cmf60sxzbsp035r7gh/credit-note` (reason_code=chargeback_accepted) → **200** `crn_01m9mqvyf3ev6tcqygrj8qf4gx`; `GET /v1/credit_notes?payment_id=uXxQOcZnBRwYVB` → **200** CN `number TEST/2627/000001` `invoice_id=inv_01m9mqv7dzfv1t2keqynz21epg` `dispute_id=dsp_01m9mqv9cmf60sxzbsp035r7gh` total=55500 `pdf_ready=true`; `GET /v1/credit_notes/{id}/pdf` → **200 application/pdf 27,585 bytes**; exit 0 (09-VERIF) | [คู่มือไทย §invoice-และ-credit-note](th-modules.md#invoice-และ-credit-note) |

### 11.6 Payouts (UAT-09)

| ขั้น | รายการ | ผลที่ควรเห็น | หลักฐาน/สถานะ | คู่มือ |
|---|---|---|---|---|
| 6.1 | key ต้องมี scope `payouts:write` เท่านั้นจึงยิง payout ได้ | เกิน scope ถูกปฏิเสธ | PASS — key ที่ tick เฉพาะ `payouts:write`: `GET /v1/payments` → **403 `insufficient_scope`**; `POST /v1/payouts` → **201** (ดู 6.2) — หมายเหตุ: บัญชี simulator ต้องมี purpose `payout` (เพิ่มผ่าน POST /dashboard/providers/{id} เพราะ checkbox purpose ในฟอร์ม dashboard แสดงแค่ one_time/subscription — providers.go:433); exit 0 (09-VERIF) | [คู่มือไทย §payout](th-modules.md#payout) |
| 6.2 | สร้าง payout → follow สถานะจนจบ | pending → processing/succeeded + masked beneficiary | PASS — `POST /v1/payouts` {amount:10000, currency:INR, beneficiary:{name, upi}} + **Idempotency-Key** → **201** `po_01m9mqxj85ewk8ngqgsn5h7b8z` status=`pending` beneficiary แสดง masked `ua••••@okhdfcbank`; `GET /v1/payouts/{id}` หลัง 2s → **200 `status=succeeded`**; `GET /v1/payouts` → **200 count=1**; exit 0 (09-VERIF) | [คู่มือไทย §payout](th-modules.md#payout) |

### 11.7 OIDC (UAT-10)

| ขั้น | รายการ | ผลที่ควรเห็น | หลักฐาน/สถานะ | คู่มือ |
|---|---|---|---|---|
| 7.1 | ตรวจว่า OIDC configured บน UAT environment ไหม | configured → รัน sign-in; ไม่ใช่ → not-configured + เหตุผล | **NOT_CONFIGURED** — `ps eww <pid staging> \| tr ' ' '\n' \| grep -c '^XPAY_OIDC_'` → **0** (ไม่มี key `XPAY_OIDC_ISSUER/CLIENT_ID/CLIENT_SECRET` ใน env ของ process staging) และ `GET /dashboard/login` → **200** ไม่มีปุ่ม/ข้อความ SSO (grep `single sign\|sso\|oidc\|sign in with` = **0** match) — ตาม `internal/config/config.go` loadOIDC ถ้า issuer ว่าง = `OIDCEnabled()=false` → `ssoEnabled()` ปิด จึงไม่มี sign-in flow ให้รัน; สนับสนุน: `go test -count=1 ./internal/oidc/` → **exit 0** `ok … 1.419s` | [คู่มือไทย §oidc](th-modules.md#oidc) |

### 11.8 MCP (UAT-10)

| ขั้น | รายการ | ผลที่ควรเห็น | หลักฐาน/สถานะ | คู่มือ |
|---|---|---|---|---|
| 8.1 | discovery ของ MCP resource | ได้ metadata ถูกต้อง | PASS — `GET /.well-known/oauth-protected-resource/mcp` → **200** `{"authorization_servers":["https://10.252.1.8:18080"],"bearer_methods_supported":["header"],"resource":"https://10.252.1.8:18080/mcp","scopes_supported":["read","logs","audit","payments","refunds"]}`; exit 0 (09-VERIF) | [คู่มือไทย §mcp](th-modules.md#mcp) |
| 8.2 | เรียก `/mcp` โดยไม่มี token | ถูกปฏิเสธ 401 | PASS — `POST /mcp` {"jsonrpc":"2.0","id":1,"method":"tools/list"} → **401** `{"error":"invalid_token"}`; `GET /mcp` → **405** (ตอบเฉพาะ POST ตาม `internal/mcp/server.go`); exit 0 (09-VERIF) | [คู่มือไทย §mcp](th-modules.md#mcp) |
| 8.3 | ชุดทดสอบ MCP endpoints/tools | ผ่าน exit 0 | PASS — `go test -count=1 ./internal/dashboard/ -run MCP` → **exit 0** `ok github.com/xpopit/xpay/internal/dashboard 1.344s` (sqlite PASS ทุกเคส; postgres SKIP เพราะไม่มี `XPAY_TEST_POSTGRES_URL`) — **+ full OAuth flow รันจริงบน staging 2026-12-13 ครบ 8 ขั้น (EXIT=0)**: 401 + `resource_metadata` → discovery 200 (`resource=https://10.252.1.8:18080/mcp`) → `POST /oauth/register` 201 → login+TOTP 200 → consent 303 (PKCE `code` 48 ตัวอักษร) → `POST /oauth/token` 200 (access+refresh) → `/mcp` `initialize`/`tools/list` (20 tools)/`tools/call list_payments` (`isError:false`) → refresh 200 — script+evidence: `/tmp/xpay-mcp-oauth/` (`run_flow.py`, `evidence/01-08*`) | [คู่มือไทย §mcp](th-modules.md#mcp) |

### 11.9 Audit / logs (UAT-10)

| ขั้น | รายการ | ผลที่ควรเห็น | หลักฐาน/สถานะ | คู่มือ |
|---|---|---|---|---|
| 9.1 | เปิดหน้า audit log | เห็นรายการกิจรรมจริง | PASS — `GET /dashboard/audit` (session) → **200** ตาราง **25 data rows** (หน้า cap ที่ `PageSize=25`; "26" เดิมนับรวม header `<tr>`) มี actions จากกิจกรรมรอบนี้ครบ: `api_key.create/revoke`, `app.create`, `app_tax_profile.set`, `provider_account.create/update`, `refund.create`, `setting.update`, `simulator.renewal`, `tax_entity.create`, `user.login`, `webhook_endpoint.create`, `dispute.accept` — **ไม่มีแถว `payout`** (normal `POST /v1/payouts` ไม่เขียน audit action; มีแค่ `payout.force_create`/`payout.resolve` ที่รอบนี้ไม่ได้รัน) — **แก้หลักฐาน 2026-12-13** (เดิมเขียนผิดว่า 26 แถว + มี `payout`); exit 0 (09-VERIF) | [คู่มือไทย §audit-และ-logs](th-modules.md#audit-และ-logs) |
| 9.2 | เปิดหน้า logs + export | ดู/export ได้ | PASS — `GET /dashboard/logs` → **200**; `GET /dashboard/logs.jsonl` → **200** **69 entries** (warn 52, error 17 — error เป็น transport ของ auto-webhook ตามข้อสังเกต); exit 0 (09-VERIF) | [คู่มือไทย §audit-และ-logs](th-modules.md#audit-และ-logs) |

### 11.10 Health / metrics (UAT-10)

| ขั้น | รายการ | ผลที่ควรเห็น | หลักฐาน/สถานะ | คู่มือ |
|---|---|---|---|---|
| 10.1 | health endpoints ของ UAT URL | `{"status":"ok"}` / `{"status":"ready"}` | PASS — `curl -fsS http://127.0.0.1:18081/healthz` → `{"status":"ok"}` **exit 0**; `curl -fsS http://127.0.0.1:18081/readyz` → `{"status":"ready"}` **exit 0** | [คู่มือไทย §health-และ-metrics](th-modules.md#health-และ-metrics) |
| 10.2 | metrics endpoint ของ instance จริง | scrape ได้มีตัวเลขจริง | PASS — วัด port จริงด้วย lsof: process staging (`paymux` PID 36558) ฟัง internal ที่ **127.0.0.1:19101** (ต่างจากตาราง [UAT-ENV](UAT-ENV.md) §1 ที่ระบุ 19100 — 19100 คืออีก instance `./bin/xpay`); `curl -fsS http://127.0.0.1:19101/metrics` → **exit 0** มี `paymux_build_info{version="dev",db="sqlite"} 1` + counter อื่น | [คู่มือไทย §health-และ-metrics](th-modules.md#health-และ-metrics) |

<a id="uat-thai-demo"></a>
## 12. UAT-06 — เดโมครบวงจรด้วยคู่มือไทย

| ขั้น | รายการ | ผลที่ควรเห็น | หลักฐาน/สถานะ | คู่มือ |
|---|---|---|---|---|
| 1 | merchant รันเดโมครบวงจรตามคู่มือไทยคนเดียว โดยไม่มี agent ช่วย (UAT-06) | เดโมจบวงจรตามคู่มือไทยโดยผู้ทดสอบเป็นคนรันเอง | **รันครบวงจรแล้ว 2026-12-13 — แต่รันโดย agent ไม่ใช่คน (owner decision 2026-12-13 อนุญาตให้ agent รันแทนข้อกำหนด "no agent assistance"; บันทึกตรง ๆ ไม่อ้างว่าเป็น human):** `go run ./examples/deposit-withdraw-sandbox` (port 8060, exit รันเป็น background) → ทำตาม [UAT-GUIDE §user-demo](UAT-GUIDE.md#user-demo) ครบ 3 ขั้นบน account `uat01`: (1) ฝาก `100` → `POST /transactions` **303** `tx=1` สำเร็จ คงเหลือ **฿100.00**; (2) ถอน `250` → **303** `tx=2` แสดง **ยอดเงินไม่เพียงพอ** คงเหลือ **฿100.00**; (3) ถอน `50` → **303** `tx=3` สำเร็จ คงเหลือ **฿50.00** — ตรงตารางผลที่ควรเห็นทุกขั้น; หน้าสุดท้าย `/tmp/uat06-final.html` (7,085 B) มี `ไม่เพียงพอ` ×1, `สำเร็จ` ×2, ฿50.00 คงเหลือ; ปิดเซิร์ฟเวอร์แล้ว (TaskStop) | [UAT-GUIDE §สำหรับผู้ทดสอบ](UAT-GUIDE.md#user-demo) |

ผลรัน gate อัตโนมัติรายคำสั่ง: [UAT-GATE-RUNS.md](UAT-GATE-RUNS.md) — คำสั่งจริง + exit จริง + สรุป output จริง
