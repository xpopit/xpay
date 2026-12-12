# คู่มือไทย: หน้าชำระเงิน (Pay page / hosted checkout)

สรุปวิธีใช้หน้าชำระเงินที่ host โดย xPay ภาษาไทย สำหรับพื้นที่ **Pay page (hosted checkout)** ของ [UAT-CHECKLIST](UAT-CHECKLIST.md) — ขั้นตอน → ผลที่คาด → วิธีแก้ปัญหา

เอกสารต้นฉบับภาษาอังกฤษ: [Payments and routing §Hosted checkout and links](payments.md#hosted-checkout-and-links), [Quickstart §7](quickstart.md#7-make-a-payment-1-minute)

## เปิด checkout_url

1. สร้าง payment ผ่าน API (ดู [คู่มือ API](th-api.md)) แล้วเก็บ `checkout_url` จากคำตอบ
2. เปิด URL นั้นในเบราว์เซอร์ — หน้าชำระเงินจะแสดงยอดและสกุลเงินของ payment
3. ปฏิบัติต่อ URL เหมือน "ความสามารถของลูกค้า" (customer capability): ห้ามวางใน log สาธารณะหรือ analytics
4. ทางเลือกอื่น: **payment links** (`/l/{slug}`) หน้าเข้าใช้ซ้ำได้/ครั้งเดียว สร้างผ่าน `/v1/payment_links` หรือ dashboard

**ผลที่คาด:** เปิดหน้าชำระเงินได้ เห็นยอด/สกุลเงินถูกต้อง — ตามพื้นที่ 4 แถว 1 ของ [UAT-CHECKLIST](UAT-CHECKLIST.md)

## จ่ายสำเร็จและพากลับ

1. ในโหมดทดสอบ กด **Succeed** บนหน้า simulator ที่ checkout พามา (ดู [คู่มือ simulator](th-simulator.md))
2. เบราว์เซอร์ถูกพาไป `return_url` ของคุณพร้อมพารามิเตอร์ `status=succeeded`
3. **ยืนยันผลบน backend เสมอ** ด้วย event `payment.succeeded` ที่ verified หรือ `GET /v1/payments/{id}` — `status` ใน return URL ไม่ได้ลงชื่อ ใครก็พิมพ์ได้ จึงไม่ใช่หลักฐาน

**ผลที่คาด:** กลับไป return URL พร้อมสถานะ succeeded และ `GET /v1/payments/{id}` ยืนยัน `status=succeeded` — ตามพื้นที่ 4 แถว 2

## ตรวจบนมือถือ

1. เปิดหน้าชำระเงินที่ viewport แคบ เช่น 360×740
2. ตรวจว่าไม่มีส่วน UI ล้นแนวนอน และปุ่มหลัก (Succeed/Fail/Authorize/Cancel ในโหมดทดสอบ) ใช้งานได้

**ผลที่คาด:** `scrollWidth = clientWidth` ไม่มี element ล้นจอ — ตามพื้นที่ 4 แถว 3

## แก้ปัญหา

| อาการ | สาเหตุที่เป็นไปได้ | วิธีแก้ |
|---|---|---|
| checkout_url เปิดไม่ได้ / 404 | URL หมดอายุ, ถูกคัดลอกไม่ครบ, หรือ base URL ของ hub เปลี่ยน | สร้าง payment ใหม่เอา URL ใหม่; ตรวจ `XPAY_BASE_URL` ที่ hub ใช้สร้างลิงก์ |
| หน้าชำระเงินแสดงยอดผิด/ว่าง | เปิด payment ผิดรายการ | ตรวจ `id` ใน URL กับ order ของคุณ |
| สร้าง payment แล้ว amount ถูกปฏิเสธ 400 | amount ไม่เป็นจำนวนเต็มบวก (minor units) | ส่ง `amount` เป็นจำนวนเต็มบวก เช่น 49900 = 499.00 — ตามพื้นที่ 4 แถว 4 |
| กลับจาก provider แล้ว order ยังค้าง | เชื่อ return URL อย่างเดียว | ยืนยันด้วย `GET /v1/payments/{id}` หรือ webhook — ดู [Reconcile uncertainty](payments.md#reconcile-uncertainty) |
| ต้องการให้ลูกค้าอยู่หน้า storefront | ใช้ JavaScript SDK | ดู [JavaScript SDK](javascript-sdk.md) — backend ส่ง action JSON ให้ `executeCheckout` เท่านั้น |
