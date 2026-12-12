# คู่มือไทย: แอปและคีย์ API (Apps / API keys)

สรุปการจัดการแอปและคีย์ภาษาไทย สำหรับพื้นที่ **Apps / API keys** ของ [UAT-CHECKLIST](UAT-CHECKLIST.md) — ขั้นตอน → ผลที่คาด → วิธีแก้ปัญหา

เอกสารต้นฉบับภาษาอังกฤษ: [Dashboard §Applications and keys](dashboard.md#applications-and-keys), [Application integration §Scopes](api-guide.md#scopes), [Access control](access-control.md)

## สร้างแอป

1. เปิด dashboard → แท็บ **Apps and keys** → สร้างแอป
2. ระบบสร้างคู่กันเสมอ: app จริง (slug ที่เลือ) + app ทดสอบ (slug ลงท้าย `-test`) คนละ id — key, webhook, บัญชีผู้ให้บริการ และรายการทั้งหมดแยกตามโหมด
3. ตรวจรายการแอปในโหมดที่เลืออยู่ (หน้า Apps แสดงแอปของโหมดปัจจุบัน)

**ผลที่คาด:** สร้างแอปสำเร็จ เห็นแอปในรายการ — ตามพื้นที่ 8 แถว 1 ของ [UAT-CHECKLIST](UAT-CHECKLIST.md)

## สร้างคีย์

1. ในหน้าแอป เปิดแท็บ **Keys** → สร้าง key พร้อม scope ที่จำเป็นน้อยที่สุด
2. **คัดลอก key ทันทีที่แสดง** — ดูย้อนหลังจากหน้าเว็บไม่ได้
3. ใช้เรียก `/v1` จาก backend:
   ```sh
   curl --fail-with-body "$XPAY_URL/v1/payments" \
     -H "Authorization: Bearer $XPAY_API_KEY"
   ```

**ผลที่คาด:** key ใช้เรียก API สำเร็จ ได้รายการ payments ของแอปนั้น — ตามพื้นที่ 8 แถว 2

## เพิกถอนคีย์

1. ในแท็บ Keys กด revoke ต่อ key ที่ไม่ใช้ (ย้าย caller แล้วค่อย revoke — ห้ามหมุน key โดยไม่อัปเดตผู้ใช้)
2. เรียก API ด้วย key เดิมทันทีหลัง revoke

**ผลที่คาด:** คำขอถูกปฏิเสธทันทีด้วย `401 authentication_error` ส่วน key ที่ยัง active ใช้ได้ตามเดิม — ตามพื้นที่ 8 แถว 3 ของ [UAT-CHECKLIST](UAT-CHECKLIST.md)

## ขอบเขตของคีย์ (scopes)

| resource | read | write |
|---|---|---|
| Payments / payment links | `payments:read` | `payments:write` |
| Refunds | `refunds:read` | `refunds:write` |
| Subscriptions | `subscriptions:read` | `subscriptions:write` |
| Invoices / credit notes | `invoices:read` | ไม่มี write API ทั่วไป |
| Payouts | `payouts:read` | `payouts:write` |

- write scope ครอบคลุม read ของ resource เดียวกัน
- key ที่ไม่ได้ตั้ง scope (legacy) มี scope ปกติ **ยกเว้น payouts ที่ต้องให้สิทธิ์ชัดเจนเสมอ** — การส่งเงินออกต้องเป็นการให้สิทธิ์โดยตั้งใจ
- scope ไม่พอ → `403 insufficient_scope`

**ผลที่คาด:** key `payments:read` ยิง write ไม่ได้ แต่อ่านได้ — ตามพื้นที่ 8 แถว 4

## แยกข้อมูลระหว่างแอป

1. ใช้ key ของ app A เรียก `GET /v1/payments`
2. ทำซ้ำกับ key ของ app B

**ผลที่คาด:** key แต่ละตัวเห็นเฉพาะ payments ของแอปตัวเอง (ขอบเขต org/app) — ตามพื้นที่ 8 แถว 5 ของ [UAT-CHECKLIST](UAT-CHECKLIST.md)

## แก้ปัญหา

| อาการ | สาเหตุที่เป็นไปได้ | วิธีแก้ |
|---|---|---|
| 401 หลังเปลี่ยน key | key เก่าถูก revoke หรือคัดลอกไม่ครบ | ใช้ key ใหม่ที่คัดลอกตอนสร้าง; ตรวจ leading/trailing space |
| 403 `insufficient_scope` | scope ไม่ครอบคลุม | สร้าง key ใหม่พร้อม scope ที่ต้องใช้ |
| เห็นข้อมูลของอีกโหมด | ใช้ key live กับข้อมูล test หรือกลับกัน | ตรวจโหมดของ key กับข้อมูลที่เรียก |
| สร้าง key แล้วหาไม่เจอ | ดูผิดโหมด/ผิดแอป | สลับโหมดและเปิดแอปที่ถูกต้อง |
| ต้องการจำกัดสิทธิ์ตามบทบาทใน dashboard | ต่างจาก key scope | ใช้ roles/custom roles — ดู [Access control](access-control.md) |
