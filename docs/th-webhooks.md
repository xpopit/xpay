# คู่มือไทย: Webhook ออกและเข้า

สรุปการส่ง/รับ webhook ภาษาไทย สำหรับพื้นที่ **Webhooks (outbound + inbound)** ของ [UAT-CHECKLIST](UAT-CHECKLIST.md) — ขั้นตอน → ผลที่คาด → วิธีแก้ปัญหา

เอกสารต้นฉบับภาษาอังกฤษ: [Webhooks and event delivery](webhooks.md)

มีทิศทางละหนึ่ง: **app webhook** (outbound) ออกจาก xPay ไปหา backend ของคุณ และ **provider webhook** (inbound) เข้ามาที่ xPay จากผู้ให้บริการ — endpoint, credential และกฎตรวจลายเซ็นต่างกัน

## ลงทะเบียน endpoint

**outbound (app webhook):**

1. เปิด **Apps → แอปของคุณ → Webhooks** เพิ่ม URL ของ receiver และ event filters ที่ต้องการ
2. บันทึก **signing secret** ที่ระบบแสดงครั้งเดียว เก็บไว้บน backend เท่านั้น
3. receiver ต้องเข้าถึงได้จาก hub — `localhost` หมายถึง host/container ของ hub เอง
4. destination ส่วนตัว/loopback ถูกบล็อกโดยค่าเริ่มต้น — ใช้ `XPAY_ALLOW_PRIVATE_WEBHOOKS=true` เฉพาะทดลองบนเครื่องตัวเองเท่านั้น

**inbound (provider webhook):**

1. เปิดบัญชีผู้ให้บริการ คัดลอก webhook URL รูปแบบ `https://your-hub.example/hooks/{provider_account_id}` (URL นี้จงใจไม่แสดงในหน้ารายการ)
2. ลงทะเบียน URL นั้นในแดชบอร์ดของผู้ให้บริการพร้อม secret ของผู้ให้บริการ (คนละตัวกับ signing secret ของ app endpoint)

**ผลที่คาด:** endpoint บันทึกสำเร็จ — ตามพื้นที่ 6 แถว 1 ของ [UAT-CHECKLIST](UAT-CHECKLIST.md)

## ยืนยันลายเซ็น

xPay ใช้รูปแบบ Standard Webhooks — header สามตัว: `webhook-id`, `webhook-timestamp`, `webhook-signature`

1. อ่าน raw request body **ก่อน** parse JSON หรือให้ middleware serialize ใหม่
2. ถอดคำนำหน้าของ secret ออกแล้ว base64-decode
3. คำนวณ HMAC-SHA256 บน bytes ดิบของ `id.timestamp.` ต่อด้วย raw body
4. เทียบกับค่า `v1,…` อย่างน้อยหนึ่งรายการด้วย constant-time compare
5. ตรวจ timestamp ในขอบเขต tolerance (ตัว verifier ของ xPay ใช้ 5 นาที)
6. ผ่านทุกขั้นแล้วจึง parse และรับ event

ใช้ library Standard Webhooks ของ stack คุณ หรือตัวอย่างที่มี test: [Go](../examples/webhook-receiver-go/main.go), [JavaScript](../examples/webhook-receiver-js/receiver.mjs), [Python](../examples/webhook-receiver/receiver.py)

**ผลที่คาด:** body ถูกดัดแปลง/ลายเซ็นผิด → ถูกปฏิเสธ — ตามพื้นที่ 6 แถว 4 (401 และไม่มีการแก้ state)

## รับซ้ำอย่างปลอดภัย

1. ตอบ **2xx เฉพาะหลัง** บันทึก event ลง inbox แบบ durable (ฐานข้อมูล/ไฟล์) แล้วเท่านั้น
2. dedupe ด้วย `(endpoint context, webhook-id)` ใน storage ที่ durable — event เดิมอาจส่งซ้ำและมาไม่เรียงลำดับ
3. รวม "เปลี่ยน order + บันทึกว่าประมวลผลแล้ว" ใน transaction เดียวกัน ห้ามส่งสินค้าซ้ำเพราะ `payment.succeeded` ถูก retry
4. event ที่ไม่รู้จักให้ ignore อย่างปลอดภัยพร้อม audit trail

**ผลที่คาด:** ส่ง event เดิมซ้ำ/Redeliver จาก hub → receiver ไม่ทำ side effect ซ้ำ — ตามพื้นที่ 6 แถว 2 ของ [UAT-CHECKLIST](UAT-CHECKLIST.md)

## webhook เข้าจากผู้ให้บริการ

1. ส่ง event เข้า `POST /hooks/{provider_account_id}` พร้อมลายเซ็นของ simulator/ผู้ให้บริการ
2. ตรวจว่า payment เปลี่ยนสถานะตาม event (`GET /v1/payments/{id}` ก่อน/หลัง)
3. ลายเซ็นผิด → ระบบปฏิเสธ 401 และไม่แตะ state ของ payment

**ผลที่คาด:** event ที่ลายเซ็นถูกต้อง → 200 และ payment ถูกอัปเดต; ลายเซ็นผิด → 401 `invalid signature` — ตามพื้นที่ 6 แถว 3-4 ของ [UAT-CHECKLIST](UAT-CHECKLIST.md)

## แก้ปัญหา

| อาการ | สาเหตุที่เป็นไปได้ | วิธีแก้ |
|---|---|---|
| delivery ล้ม "resolves to a private address" | destination เป็น loopback/ส่วนตัว | บน local demo ตั้ง `XPAY_ALLOW_PRIVATE_WEBHOOKS=true`; บน staging ใช้ endpoint ที่เข้าถึงได้จริง |
| receiver ได้ event แต่ verify ล้ม | ใช้ JSON ที่ serialize ใหม่แทน raw body หรือเทียบ signature ผิดวิธี | ยึด raw bytes + ขั้นตอนในหัวข้อ ยืนยันลายเซ็น |
| event หาย/ไม่มา | endpoint ผิดโหมด (test endpoint รับเฉพาะ test event) | สลับโหมด dashboard ก่อนแก้ endpoint หรือลงทะเบียนทั้งสองโหมด |
| ส่งซ้ำแล้ว side effect ซ้ำ | ไม่มี durable inbox/dedupe | บันทึก `webhook-id` ก่อนทำอย่างอื่น |
| ต้องการดูผลส่งซ้ำ | ดูหน้า payment → Webhooks | ใช้ **Retry** ต่อ endpoint หรือ **Redeliver to all** — ดู [Retries, failure, and replay](webhooks.md#retries-failure-and-replay) |
