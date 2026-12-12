# คู่มือไทย: การคืนเงิน (Refunds)

สรุปวิธีคืนเงินภาษาไทย สำหรับพื้นที่ **Refunds** ของ [UAT-CHECKLIST](UAT-CHECKLIST.md) — ขั้นตอน → ผลที่คาด → วิธีแก้ปัญหา

เอกสารต้นฉบับภาษาอังกฤษ: [Payments §Refund captured funds](payments.md#refund-captured-funds), [Dashboard §Trace a payment](dashboard.md#trace-a-payment)

## คืนเงินเต็มจำนวน

1. เริ่มจาก payment ที่สำเร็จแล้ว (มี attempt ที่ succeeded) ในโหมด test/simulator
2. เรียก `POST /v1/payments/{id}/refund` ด้วย key ที่มี scope `refunds:write` และ `Idempotency-Key`:
   ```sh
   curl --fail-with-body "$XPAY_URL/v1/payments/$PAYMENT_ID/refunds" \
     -H "Authorization: Bearer $XPAY_API_KEY" \
     -H "Content-Type: application/json" \
     -H "Idempotency-Key: order-1048-refund-1" \
     -d '{"amount":10000,"reason":"customer request"}'
   ```
3. ติดตามสถานะ refund ด้วย `GET /v1/refunds/{id}` หรือ event `refund.succeeded` / `refund.failed` — การสร้างอย่างเดียว **ยังไม่** เป็นการยืนยันจาก provider

**ผลที่คาด:** refund สถานะ `succeeded`; payment มี `amount_refunded` เต็มยอดและ flag `refunded_full` — **หมายเหตุตามจริง**: หลังคืนเต็ม สถานะ API ของ payment ยังเป็น `succeeded` (ตรวจจาก `amount_refunded` + flag + badge "refunded" ใน dashboard) — ตามพื้นที่ 7 แถว 1 ของ [UAT-CHECKLIST](UAT-CHECKLIST.md)

## คืนเงินบางส่วน

1. เรียก endpoint เดิมกับ `amount` ที่น้อยกว่ายอดที่จ่าย (minor units)
2. ตรวจ `GET /v1/payments/{id}` และ trace ledger ใน dashboard

**ผลที่คาด:** `amount_refunded` เพิ่มตามยอดที่ขอ; payment คงสถานะ lifecycle เดิม (partial refund ไม่เปลี่ยนชื่อสถานะ); ledger มีรายการ Refund สะท้อนยอด — ตามพื้นที่ 7 แถว 2

## ข้อผิดพลาดการคืนเงิน

| กรณี | ผลที่คาด |
|---|---|
| ขอเกินยอดที่คืนได้ | `409 refund_amount_exceeds_balance` พร้อมยอดคงเหลือที่คืนได้ ไม่มี refund ถูกสร้าง |
| payment ยังไม่ captured (created ยังไม่ succeed) | `409 not_refundable` — ไม่มี movement of money |
| key ไม่มี scope `refunds:write` | `403 insufficient_scope` |

**ผลที่คาด:** ตรงตามพื้นที่ 7 แถว 3 และแถว 5 ของ [UAT-CHECKLIST](UAT-CHECKLIST.md)

## ตรวจผลผ่าน trace

1. เปิดหน้า payment ใน dashboard หลังคืนเงิน
2. ตรวจ **Timeline** (รายการ Refund ใครทำเมื่อไร), **Money** (ยอด refunded) และ ledger entries

**ผลที่คาด:** เห็น refund ทุกรายการ + ledger `Refunded -…` + flag ตรง — ตามพื้นที่ 7 แถว 4 ของ [UAT-CHECKLIST](UAT-CHECKLIST.md)

## แก้ปัญหา

| อาการ | สาเหตุที่เป็นไปได้ | วิธีแก้ |
|---|---|---|
| refund ค้าง `pending` | กำลังส่งให้ provider | ติดตาม `GET /v1/refunds/{id}` หรือ event — ดู [Reconcile uncertainty](payments.md#reconcile-uncertainty) |
| 409 `refund_amount_exceeds_balance` | ยอดเกินที่ยังไม่ถูกคืน | คำนวณจาก `amount - amount_refunded` ของ payment |
| 409 `not_refundable` | payment ไม่มี attempt ที่ succeeded | ตรวจสถานะก่อน หรือคืนเงินหลัง capture เท่านั้น |
| คืนเงินแล้วแต่ invoice ยอดเดิม | เอกสารออกแล้วแก้ไม่ได้ | ออก **credit note** แทน — ดู [คู่มือโมดูลขยาย §Invoice และ credit note](th-modules.md) |
| ต้องการยกเลิกก่อนจ่าย | ยังไม่ใช่ refund | ใช้ `POST /v1/payments/{id}/cancel` — ดู [Cancel an unpaid payment](payments.md#cancel-an-unpaid-payment) |
