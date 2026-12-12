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
| ตัวอย่าง (ไม่ใช่แถวตรวจสอบ) | เปิด hub ครั้งแรกและทำ setup wizard | ตั้งค่าสำเร็จ เข้า dashboard ได้ | ยังไม่รัน (Phase 8) | [quickstart §3](quickstart.md#3-first-run-setup-1-minute) |

- คอลัมน์ **หลักฐาน/สถานะ** เริ่มต้นเป็น `ยังไม่รัน (Phase 8)` ทุกแถว — เติมผลจริงเฉพาะตอนรันใน Phase 8 เท่านั้น ห้ามใส่ PASS ก่อนรันจริง
- คอลัมน์ **คู่มือ** ลิงก์เอกสาร usage ที่มีจริงใน repo เท่านั้น (ส่วนคู่มือไทยของแต่ละพื้นที่ จะถูกเพิ่ม/สลับใน Phase 10)
- หลักฐาน (UAT-GUIDE §8.2): ทุกชุดที่รันต้องมี (1) คำสั่งจริง copy-paste ได้ (2) exit code จริง (3) output/สรุปจริง (4) path ของ log

---

<a id="uat-setup"></a>
## 1. Setup / first-run

| ขั้น | รายการ | ผลที่ควรเห็น | หลักฐาน/สถานะ | คู่มือ |
|---|---|---|---|---|
| 1 | เปิด hub ครั้งแรกและทำ first-run setup | ตั้งค่าสำเร็จ เข้า dashboard ได้ | ยังไม่รัน (Phase 8) | [quickstart §3](quickstart.md#3-first-run-setup-1-minute) |
| 2 | build/ติดตั้งตาม installation แล้วยืนยันว่า hub ทำงาน | ได้ binary และยืนยัน working installation ผ่านตามขั้นตอน | ยังไม่รัน (Phase 8) | [installation](installation.md) |
| 3 | สร้าง app แรกจากแท็บ Apps and keys ใน dashboard | สร้างแอปสำเร็จ และเห็น API key สำหรับเรียก `/v1` | ยังไม่รัน (Phase 8) | [dashboard §Applications and keys](dashboard.md#applications-and-keys) |
| 4 | เพิ่ม provider ชนิด Simulator (test mode) แล้วเชื่อมกับ app แรก | บัญชี simulator ถูกสร้างใน test mode โดยไม่ต้องตั้งค่าเพิ่ม | ยังไม่รัน (Phase 8) | [quickstart §4](quickstart.md#4-add-the-simulator-1-minute) |
| 5 | login แล้วตรวจหน้า dashboard หลังเข้าสู่ระบบ | เห็น navigation/roles ตามสิทธิ์ของบัญชีที่ login | ยังไม่รัน (Phase 8) | [dashboard §Navigation and roles](dashboard.md#navigation-and-roles) |

---

<a id="uat-api-v1"></a>
## 2. API /v1

| ขั้น | รายการ | ผลที่ควรเห็น | หลักฐาน/สถานะ | คู่มือ |
|---|---|---|---|---|
| 1 | สร้าง API key แล้วเรียก `GET /v1/payments` ด้วย Bearer | ได้ JSON รายการ payments ตามรูปแบบในเอกสาร | ยังไม่รัน (Phase 8) | [api-guide §Authenticate](api-guide.md#authenticate-from-your-backend) |
| 2 | สร้าง payment ด้วย `POST /v1/payments` + `Idempotency-Key` (ยอดเป็น minor units) | ได้ payment ใหม่พร้อม `checkout_url` และยอดถูกต้อง (เช่น 49900 = 499.00) | ยังไม่รัน (Phase 8) | [api-guide §Create a payment](api-guide.md#create-a-payment) |
| 3 | เรียกซ้ำด้วย `Idempotency-Key` เดิมแล้วได้ผลเดิม (idempotency) | ไม่สร้าง payment ซ้ำ และได้คำตอบชุดเดิม | ยังไม่รัน (Phase 8) | [api-guide §Retry writes idempotently](api-guide.md#retry-writes-idempotently) |
| 4 | เรียก API โดยไม่มี scope ที่จำเป็น | ได้ error shape ตามเอกสารพร้อมสถานะ 403 | ยังไม่รัน (Phase 8) | [api-guide §Errors and rate limits](api-guide.md#errors-and-rate-limits) |

---

<a id="uat-console"></a>
## 3. Operator console (dashboard)

| ขั้น | รายการ | ผลที่ควรเห็น | หลักฐาน/สถานะ | คู่มือ |
|---|---|---|---|---|
| 1 | login แล้วตรวจ Navigation/roles | เห็นเมนูและหน้าตามสิทธิ์ของ role ที่ใช้ | ยังไม่รัน (Phase 8) | [dashboard §Navigation and roles](dashboard.md#navigation-and-roles) |
| 2 | เปิดรายการ payments แล้ว trace 1 รายการ | เห็น attempt, ledger entries, events และ webhook deliveries ครบของรายการนั้น | ยังไม่รัน (Phase 8) | [dashboard §Trace a payment](dashboard.md#trace-a-payment) |
| 3 | ตรวจแท็บ Apps and keys | เห็นรายการ app และ key ที่สร้างไว้ตรงตามที่ทำในพื้นที่ 1 | ยังไม่รัน (Phase 8) | [dashboard §Applications and keys](dashboard.md#applications-and-keys) |
| 4 | ตรวจ Settings and inheritance | เห็นค่าที่สืบทอดจาก org ลงมาถึง app ตามที่เอกสารอธิบาย | ยังไม่รัน (Phase 8) | [dashboard §Settings and inheritance](dashboard.md#settings-and-inheritance) |

---

<a id="uat-paypage"></a>
## 4. Pay page (hosted checkout)

| ขั้น | รายการ | ผลที่ควรเห็น | หลักฐาน/สถานะ | คู่มือ |
|---|---|---|---|---|
| 1 | สร้าง payment link / hosted checkout แล้วเปิด URL ของ pay page | เปิดหน้าชำระเงินได้และแสดงยอด/สกุลเงินถูกต้อง | ยังไม่รัน (Phase 8) | [payments §Hosted checkout and links](payments.md#hosted-checkout-and-links) |
| 2 | จ่ายด้วย simulator ให้สำเร็จ แล้วดูการพากลับไปที่ return URL | กลับไปที่ return URL พร้อมสถานะ succeeded | ยังไม่รัน (Phase 8) | [payments §End-to-end lifecycle](payments.md#end-to-end-lifecycle) |
| 3 | ตรวจหน้า pay page บนมือถือ/ความกว้าง 360px ขั้นพื้นฐาน | ใช้งานได้ที่ 360px ไม่มีส่วนของ UI ล้นจอ | ยังไม่รัน (Phase 8) | [payments §Hosted checkout and links](payments.md#hosted-checkout-and-links) |
| 4 | ตรวจ error เมื่อ amount ผิด/ไม่ถูกต้อง | ได้ error ตามรูปแบบ API และไม่มี payment ถูกสร้าง | ยังไม่รัน (Phase 8) | [api-guide §Errors and rate limits](api-guide.md#errors-and-rate-limits) |

---

<a id="uat-simulator"></a>
## 5. Checkout simulator

| ขั้น | รายการ | ผลที่ควรเห็น | หลักฐาน/สถานะ | คู่มือ |
|---|---|---|---|---|
| 1 | เปิดหน้า simulator หลังติดตั้งบัญชี simulator แล้ว | เห็นปุ่ม simulator ตามที่ quickstart อธิบาย | ยังไม่รัน (Phase 8) | [quickstart §4](quickstart.md#4-add-the-simulator-1-minute) |
| 2 | กดปุ่ม **Succeed** บนหน้า simulator | payment เป็น succeeded และมี webhook `payment.succeeded` | ยังไม่รัน (Phase 8) | [quickstart §7](quickstart.md#7-make-a-payment-1-minute) |
| 3 | กดปุ่ม **Decline/Fail** บนหน้า simulator | attempt ล้มเหลวด้วย `failure_code` ตามที่คาด และ payment ยังชำระได้อีก | ยังไม่รัน (Phase 8) | [quickstart §9](quickstart.md#9-try-the-awkward-cases) |
| 4 | ลองเคส awkward (amount ผิด/ข้อมูลขาด) ตามตาราง quickstart §9 | ผลตรงตามตาราง awkward cases ทุกแถวที่ลอง | ยังไม่รัน (Phase 8) | [quickstart §9](quickstart.md#9-try-the-awkward-cases) |

---

<a id="uat-webhooks"></a>
## 6. Webhooks (outbound + inbound)

| ขั้น | รายการ | ผลที่ควรเห็น | หลักฐาน/สถานะ | คู่มือ |
|---|---|---|---|---|
| 1 | **outbound** — ลงทะเบียน endpoint แล้วส่ง event ที่ลงชื่อ Standard Webhooks ให้ receiver | receiver ตรวจ signature ผ่านและรับ event ได้ | ยังไม่รัน (Phase 8) | [webhooks §Register the endpoints](webhooks.md#register-the-endpoints) |
| 2 | **outbound** — ส่งซ้ำ (retry/replay) event เดิมไปที่ receiver | receiver ไม่ทำ side effect ซ้ำ (idempotent) | ยังไม่รัน (Phase 8) | [webhooks §Acknowledge durably, process idempotently](webhooks.md#acknowledge-durably-process-idempotently) |
| 3 | **inbound** — webhook จาก provider (mode simulator) เข้า `POST /hooks/{provider_account_id}` | payment ถูกอัปเดตตาม event ที่รับเข้า | ยังไม่รัน (Phase 8) | [webhooks §Verify the exact bytes](webhooks.md#verify-the-exact-bytes) |
| 4 | **inbound** — ส่ง webhook ที่ signature ไม่ถูกต้องเข้ามา | ถูกปฏิเสธ และไม่มีการแก้ไข state ของ payment | ยังไม่รัน (Phase 8) | [webhooks §Verify the exact bytes](webhooks.md#verify-the-exact-bytes) |

---

<a id="uat-refunds"></a>
## 7. Refunds

| ขั้น | รายการ | ผลที่ควรเห็น | หลักฐาน/สถานะ | คู่มือ |
|---|---|---|---|---|
| 1 | สร้าง payment สำเร็จด้วย test mode/simulator แล้วเรียก `POST /v1/payments/{id}/refund` (ยอดเต็ม) | refund สำเร็จ และ payment สถานะเป็น refunded | ยังไม่รัน (Phase 8) | [payments §Refund captured funds](payments.md#refund-captured-funds) |
| 2 | ขอ refund บางส่วน (partial) แล้วตรวจ payment amount/ledger | ยอด refund บางส่วนถูกบันทึกลง ledger และยอดคงเหลือของ payment สะท้อนถูกต้อง | ยังไม่รัน (Phase 8) | [payments §Refund captured funds](payments.md#refund-captured-funds) |
| 3 | ขอ refund เกินยอดที่จ่าย (test mode/simulator) | ถูกปฏิเสธด้วย error ที่คาด และไม่มี refund ถูกสร้าง | ยังไม่รัน (Phase 8) | [payments §Refund captured funds](payments.md#refund-captured-funds) |
| 4 | ตรวจสถานะ payment หลัง refund ผ่าน trace | สถานะ/ยอดคงเหลือของ payment เปลี่ยนตามที่คาด และ trace แสดง refund ครบ | ยังไม่รัน (Phase 8) | [dashboard §Trace a payment](dashboard.md#trace-a-payment) |
| 5 | ขอ refund กับ payment ที่ยังไม่ captured | ถูกปฏิเสธด้วย error ที่คาด และไม่มีการเคลื่อนไหวเงิน | ยังไม่รัน (Phase 8) | [payments §Refund captured funds](payments.md#refund-captured-funds) |

---

<a id="uat-apps-keys"></a>
## 8. Apps / API keys

| ขั้น | รายการ | ผลที่ควรเห็น | หลักฐาน/สถานะ | คู่มือ |
|---|---|---|---|---|
| 1 | สร้าง app ใหม่จากแท็บ Apps and keys | สร้าง app สำเร็จ และเห็น app ในรายการ | ยังไม่รัน (Phase 8) | [dashboard §Applications and keys](dashboard.md#applications-and-keys) |
| 2 | สร้าง API key ของ app นั้น แล้วใช้เรียก `/v1` ด้วย Bearer | เรียก API สำเร็จและได้คำตอบตามรูปแบบเอกสาร | ยังไม่รัน (Phase 8) | [api-guide §Authenticate from your backend](api-guide.md#authenticate-from-your-backend) |
| 3 | revoke key แล้วเรียก `/v1` ด้วย key เดิมทันที | ถูกปฏิเสธทันที (401/403) ตามที่คาด | ยังไม่รัน (Phase 8) | [dashboard §Applications and keys](dashboard.md#applications-and-keys) |
| 4 | ตรวจ scopes ของ key ที่สร้าง | key มี scope ตรงตามที่เลือก และเรียกเกิน scope ไม่ได้ | ยังไม่รัน (Phase 8) | [api-guide §Scopes](api-guide.md#scopes) |
| 5 | ใช้ key ของ app หนึ่งเรียกทรัพยากรของ app อื่น (ข้าม app) | ไม่เห็น/ไม่ถูกต้อง — ถูกปฏิเสธตามขอบเขต org/app | ยังไม่รัน (Phase 8) | [access control](access-control.md) |

---

<a id="uat-providers-routing"></a>
## 9. Providers / routing

| ขั้น | รายการ | ผลที่ควรเห็น | หลักฐาน/สถานะ | คู่มือ |
|---|---|---|---|---|
| 1 | เพิ่ม provider account ชนิด test mode/simulator แล้วเชื่อมกับ app | บัญชีถูกสร้างใน test mode และพร้อมใช้โดยไม่ตั้งค่าเพิ่ม | ยังไม่รัน (Phase 8) | [dashboard §Provider accounts](dashboard.md#provider-accounts) |
| 2 | ตรวจหน้า capability matrix ของ connectors | เห็น capabilities แต่ละตัวตรงกับที่ connector declare | ยังไม่รัน (Phase 8) | [capabilities](capabilities.md) |
| 3 | ตั้ง routing rule (test mode/simulator) แล้วสร้าง payment | payment เลือก route ตาม rule ที่คาด | ยังไม่รัน (Phase 8) | [payments §Routing hierarchy](payments.md#routing-hierarchy) |
| 4 | ปิด route ที่ payment จะใช้ แล้วสร้าง payment ใหม่ | ได้ `ErrNoRoute` หรือข้อความ error ที่คาด และไม่มี payment ค้างครึ่งทาง | ยังไม่รัน (Phase 8) | [payments §Routing hierarchy](payments.md#routing-hierarchy) |
| 5 | จำลอง primary route ล้มเหลว (simulator) แล้วดู fallback | fallback route ถูกเลือกอัตโนมัติและ payment ดำเนินต่อได้ | ยังไม่รัน (Phase 8) | [payments §Routing hierarchy](payments.md#routing-hierarchy) |

---

<a id="uat-settings"></a>
## 10. Settings

| ขั้น | รายการ | ผลที่ควรเห็น | หลักฐาน/สถานะ | คู่มือ |
|---|---|---|---|---|
| 1 | เปลี่ยน org settings แล้วตรวจผลกับ app ลูก | ค่าใหม่สืบทอดไปยัง app ที่ไม่ได้ override | ยังไม่รัน (Phase 8) | [dashboard §Settings and inheritance](dashboard.md#settings-and-inheritance) |
| 2 | ตั้งค่า override ระดับ app แล้วตรวจ inheritance | ค่าของ app ทับค่า org เฉพาะที่ override ที่เหลือยังสืบทอด | ยังไม่รัน (Phase 8) | [configuration §Organization settings and app overrides](configuration.md#organization-settings-and-app-overrides) |
| 3 | ตั้งค่าที่เกี่ยวกับ webhook/ops แล้วตรวจผล | การตั้งค่ามีผลกับพฤติกรรมจริง (เช่น การส่ง/ปลายทาง) ตามที่คาด | ยังไม่รัน (Phase 8) | [configuration §Email and operational alerts](configuration.md#email-and-operational-alerts) |
| 4 | เปลี่ยนค่าหนึ่งแล้วเปลี่ยนกลับเป็นค่าเดิม | ค่ากลับเป็นค่าเดิมถูกต้องทุกฟิลด์ที่แตะ | ยังไม่รัน (Phase 8) | [dashboard §Settings and inheritance](dashboard.md#settings-and-inheritance) |
| 5 | ตรวจค่าเริ่มต้น (default) เมื่อไม่เคยตั้งค่านั้น | ค่าตรงตามค่าเริ่มต้นที่เอกสารกำหนด | ยังไม่รัน (Phase 8) | [configuration §Organization settings and app overrides](configuration.md#organization-settings-and-app-overrides) |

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

ผลรัน gate อัตโนมัติรายคำสั่ง: [UAT-GATE-RUNS.md](UAT-GATE-RUNS.md) — คำสั่งจริง + exit จริง + สรุป output จริง
