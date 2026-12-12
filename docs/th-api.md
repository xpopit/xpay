# คู่มือไทย: API /v1

สรุปวิธีเรียก REST API ของ hub เป็นภาษาไทยสำหรับพื้นที่ **API /v1** ของ [UAT-CHECKLIST](UAT-CHECKLIST.md) — ขั้นตอน → ผลที่คาด → วิธีแก้ปัญหา

เอกสารต้นฉบับภาษาอังกฤษ: [Application integration](api-guide.md), [OpenAPI](openapi.yaml)

## ยืนยันตัวตนด้วย Bearer

1. สร้าง app ใน dashboard แล้วคัดลอก API key ตอนที่ระบบแสดง (ดู [คู่มือตั้งค่า](th-setup.md))
2. ส่ง key เป็น bearer token จาก **backend เท่านั้น** — ห้ามฝังใน browser, app มือถือ, URL สาธารณะ หรือ source control:
   ```sh
   curl --fail-with-body "$XPAY_URL/v1/payments?limit=20" \
     -H "Authorization: Bearer $XPAY_API_KEY"
   ```
3. key หนึ่งตัวระบุทั้ง app และโหมด (test/live) — key ของ app หนึ่งดึงข้อมูลของอีก app ไม่ได้ และ key live ไม่เห็นรายการ test

**ผลที่คาด:** `GET /v1/payments` ตอบ 200 พร้อม `{"object":"list"}` — ตามพื้นที่ 2 แถว 1 ของ [UAT-CHECKLIST](UAT-CHECKLIST.md)

## สร้าง payment

1. เรียก `POST /v1/payments` พร้อม header `Idempotency-Key` คงที่ต่อ logical write หนึ่งครั้ง:
   ```sh
   curl --fail-with-body "$XPAY_URL/v1/payments" \
     -H "Authorization: Bearer $XPAY_API_KEY" \
     -H "Content-Type: application/json" \
     -H "Idempotency-Key: order-1048-payment-1" \
     -d '{"amount":49900,"currency":"INR","order_ref":"order-1048","description":"Pro plan"}'
   ```
2. `amount` เป็น **minor units** เสมอ: `49900` = 499.00 (ตามสกุล currency นั้น)
3. เก็บ `id` ของ payment ไว้เทียบกับ order ของร้านค้า แล้วพาลูกค้าไป `checkout_url` ที่ได้ (โหมด hosted)

**ผลที่คาด:** ตอบ **201** พร้อม payment object และ `checkout_url` — 201 หมายถึงสร้าง payment + checkout แล้ว **ยังไม่** หมายถึงเงินเข้า; ยืนยันการจ่ายด้วย event `payment.succeeded` หรือ `GET /v1/payments/{id}` เท่านั้น ห้ามเชื่อ return URL (ตาม [Quickstart §7](quickstart.md#7-make-a-payment-1-minute))

## เรียกซ้ำอย่างปลอดภัย (idempotency)

1. เก็บ `Idempotency-Key` ต่อ logical write หนึ่งตัว (ยาวสุด 255 ตัวอักษร) ใช้ซ้ำกับ method/path/body เดิมเมื่อ retry — เก็บคำตอบไว้ 24 ชั่วโมง
2. ผลที่อาจเจอ:
   - คำขอซ้ำที่สมบูรณ์ → ได้คำตอบเดิมพร้อม `Idempotent-Replay: true` ไม่สร้างซ้ำ
   - key เดิมแต่ body ต่าง → `409 idempotency_key_reuse`
   - คำขอซ้ำกำลังทำงานอยู่ → `409 idempotency_in_progress` (retry ใหม่ภายหลัง)
3. `POST /v1/payouts` **บังคับ** header นี้ (ไม่มี → 400) เพราะยิงเงินซ้ำสองครั้งไม่สามารถย้อนกลับได้

**ผลที่คาด:** เรียกซ้ำด้วย key เดิมได้คำตอบชุดเดิม ไม่มี payment ถูกสร้างซ้ำ — ตามพื้นที่ 2 แถว 3 ของ [UAT-CHECKLIST](UAT-CHECKLIST.md)

## ข้อผิดพลาดและอัตราการเรียก

ข้อผิดพลาดทุกครั้งมีรูปแบบเดียว: `{"error":{"type":"…","message":"…","request_id":"…"}}`

| สถานะ | ตรวจอะไร |
|---|---|
| 400 / 413 | schema, field ที่ขาด, ชนิดของ amount, ขนาด body |
| 401 | bearer token, key ถูกเพิกถอน, ไม่มี authentication |
| 403 | scope ของ key กับ operation ที่เรียก (เช่น `payments:read` แต่ส่ง write) |
| 404 | identifier, app เจ้าของ, โหมด test/live |
| 409 | สถานะทรัพยากร, ยอดที่คืนได้, ความขัดแย้งของ idempotency |
| 422 | ความสามารถของ provider, routing, สกุลเงิน, mandate |
| 429 | rate limit ต่อ key (20 requests/วินาที) — เคารพ `Retry-After` |
| 5xx | จด `request_id` แล้ว retry คำขอ logical เดิมอย่างระมัดระวัง |

**ผลที่คาด:** error ตรงรูปแบบเอกสารทุกครั้ง เช่น `amount=-5` → 400 `invalid_request`, key ไม่มี scope → 403 `insufficient_scope` — ตามพื้นที่ 2 แถว 4 และพื้นที่ 4 แถว 4 ของ [UAT-CHECKLIST](UAT-CHECKLIST.md)

## แก้ปัญหา

| อาการ | สาเหตุที่เป็นไปได้ | วิธีแก้ |
|---|---|---|
| 401 ทุกครั้ง | key ผิด/ถูกเพิกถอน/คนละโหมด | ตรวจค่า `Authorization`, สร้าง key ใหม่, ตรงโหมด test กับข้อมูลที่เรียก |
| 403 `insufficient_scope` | scope ไม่ครอบคลุม operation | สร้าง key เพิ่ม scope ที่ต้องใช้ หรือเรียก operation ที่ key มีสิทธิ์ |
| 404 ทั้งที่มี payment | คนละ app หรือคนละโหมด | ตรวจว่า key ชี้ app ที่เป็นเจ้าของรายการ และ test/live ตรงกัน |
| 409 `idempotency_key_reuse` | ใช้ key เดิมกับ body ต่าง | สร้าง key ใหม่ต่อ logical write ใหม่ |
| 422 `no_route` / `currency_not_accepted` | ไม่มีเส้นทาง/สกุลเงินไม่ผ่าน rule | ดู [คู่มือผู้ให้บริการและเส้นทาง](th-providers.md) |
| 429 | เร็วเกิน limit ต่อ key | ใช้ backoff แบบ exponential + jitter ห้าม retry ทันที |

รายละเอียดเต็ม: [Errors and rate limits](api-guide.md#errors-and-rate-limits)
