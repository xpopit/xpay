# คู่มือไทย: Checkout simulator

สรุปวิธีใช้ตัวจำลอง checkout ภาษาไทย สำหรับพื้นที่ **Checkout simulator** ของ [UAT-CHECKLIST](UAT-CHECKLIST.md) — ขั้นตอน → ผลที่คาด → วิธีแก้ปัญหา

เอกสารต้นฉบับภาษาอังกฤษ: [Quickstart §4](quickstart.md#4-add-the-simulator-1-minute), [Quickstart §9](quickstart.md#9-try-the-awkward-cases), [Connectors §The simulator](connectors.md#the-simulator-a-built-in-connector-for-test-mode)

## เปิดหน้า simulator

1. เพิ่มบัญชี Simulator (test mode) ผูกกับ app ตาม [คู่มือตั้งค่า](th-setup.md)
2. สร้าง payment แล้วเปิด `checkout_url` — ระบบพาไปหน้า `/sim/{ref}` ของ simulator
3. หน้า simulator มีปุ่ม: **Succeed**, **Fail**, **Authorize**, **Cancel** พร้อมเคสพิเศษ **Pending→succeed** และ **Late success**

**ผลที่คาด:** เห็น `<title>Simulator checkout</title>` และปุ่มครบ — ตามพื้นที่ 5 แถว 1 ของ [UAT-CHECKLIST](UAT-CHECKLIST.md)

## กด Succeed

1. กด **Succeed** บนหน้า simulator
2. ตรวจสถานะผ่าน API: `GET /v1/payments/{id}`

**ผลที่คาด:** `status=succeeded` และมี event `payment.succeeded` ส่งออกไปยัง endpoint ที่ลงทะเบียนไว้ (ถ้ามี receiver ต่ออยู่จะเห็น event นี้ใน inbox) — ตามพื้นที่ 5 แถว 2

## กด Fail

1. กด **Fail** บนหน้า simulator
2. ตรวจ `GET /v1/payments/{id}`

**ผลที่คาด:** `status=failed` และ attempt แรกมี `failure_code` (เคสจำลอง: `simulated_failure`) — payment **ยังชำระได้อีก**: เปิด checkout ซ้ำแล้วกด Succeed ได้สำเร็จ (attempt ใหม่) — ตามพื้นที่ 5 แถว 3

## เคส awkward

ลองตามตารางใน [Quickstart §9](quickstart.md#9-try-the-awkward-cases) แล้วเทียบผล:

| เคส | ผลที่คาด |
|---|---|
| Authorize only | `status=requires_action`, attempt pending, หน้า simulator เสนอปุ่ม **Capture** |
| Cancel จากสถานะ created | `status=failed`, `failure_code=canceled` |
| Pending→succeed / Late success | success ย้อนหลังเคลื่อน payment ไป succeeded พร้อม late flag (ตามกฎ late ใน [payments](payments.md#end-to-end-lifecycle)) |

**ผลที่คาด:** ผลตรงตามตาราง awkward cases ทุกแถวที่ลอง — ตามพื้นที่ 5 แถว 4 ของ [UAT-CHECKLIST](UAT-CHECKLIST.md)

## แก้ปัญหา

| อาการ | สาเหตุที่เป็นไปได้ | วิธีแก้ |
|---|---|---|
| ไม่เห็นหน้า/ปุ่ม simulator | บัญชี simulator ไม่ถูกผูกกับ app หรืออยู่ผิดโหมด | เพิ่ม/ตรวจบัญชีใน **Providers** ให้ผูก app และเป็น test mode |
| กด Succeed แล้ว webhook ไม่ออก | ยังไม่ลงทะเบียน endpoint หรือ receiver ไม่ถึง | ดู [คู่มือ Webhook](th-webhooks.md) |
| ต้องการจำลอง dispute/payout | simulator รองรับผ่านปุ่ม/endpoint อื่น | ดู [คู่มือโมดูลขยาย](th-modules.md) |
| ผลไม่ตรงตาราง awkward | ตรวจ payment state ปัจจุบันก่อน | ใช้ `GET /v1/payments/{id}` เป็นหลัก ไม่คาดเดาจากหน้า |
