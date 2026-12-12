# คู่มือไทย: การตั้งค่า (Settings)

สรุปการตั้งค่าภาษาไทย สำหรับพื้นที่ **Settings** ของ [UAT-CHECKLIST](UAT-CHECKLIST.md) (รวมบรรทัด "ตรวจ Settings and inheritance" ในพื้นที่ 3) — ขั้นตอน → ผลที่คาด → วิธีแก้ปัญหา

เอกสารต้นฉบับภาษาอังกฤษ: [Configuration §Organization settings and app overrides](configuration.md#organization-settings-and-app-overrides), [Dashboard §Settings and inheritance](dashboard.md#settings-and-inheritance)

## สืบทอดจากองค์กร

1. เปิด **Settings** (ระดับองค์กร) เปลี่ยนค่าหนึ่ง เช่น `payment_ttl` (อายุ payment) แล้วบันทึก
2. เปิดหน้า **Settings ของ app** ที่ **ไม่ได้** override ค่านั้น ดูช่อง **Effective value** และ **Source**

**ผลที่คาด:** app ที่ไม่ override เห็นค่าใหม่ที่สืบทอดจาก org (`Source=org`) — ตามพื้นที่ 10 แถว 1 ของ [UAT-CHECKLIST](UAT-CHECKLIST.md)

## override ระดับแอป

1. ในหน้า Settings ของ app เปลี่ยนค่าเดียวกันเป็นค่าอื่น แล้วบันทึก (มี dialog ยืนยันก่อน save)
2. เทียบกับ app อีกตัวที่ไม่ได้ override

**ผลที่คาด:** app ที่ override เห็นค่าตัวเอง (`Source=app`) ส่วน app อื่นยังสืบทอดค่า org — ค่า org ทับเฉพาะฟิลด์ที่ override ที่เหลือยังสืบทอด; กด **Reset** การ override จะกลับไปสืบทอด (ไม่ได้คัดลอกค่า org ณ ตอนกด) — ตามพื้นที่ 10 แถว 2

## ตั้งค่า webhook และ ops

1. เปลี่ยนค่าที่เกี่ยวกับการส่ง/การแจ้งเตือน เช่น `webhook_retry_schedule`, email/Telegram alerts (ดู [Email and operational alerts](configuration.md#email-and-operational-alerts))
2. ยืนยันผล **ด้วยพฤติกรรมจริง** ไม่ใช่แค่ค่าที่บันทึก

**ผลที่คาด (รายงานตรง ๆ):** ค่าบันทึกได้ แต่รอบ UAT พบ **known gap**: `webhook_retry_schedule` ตั้งค่าได้แต่โค้ดยังไม่ส่งค่าเข้า outbound (`pkg/hub/xpay.go:273` `outbound.New(...)` ไม่มี RetrySchedule — ตรง UAT-GUIDE §10.1) จึงยังไม่มีหลักฐานว่ามีผลกับการส่งจริง — ตามพื้นที่ 10 แถว 3 ของ [UAT-CHECKLIST](UAT-CHECKLIST.md)

## ค่าเริ่มต้นและการย้อนกลับ

1. ตรวจค่าเริ่มต้น: หน้า settings แสดง "Default: …" ทุกค่า (เช่น `payment_ttl` Default 30 minutes)
2. เปลี่ยนค่า → บันทึก → เปลี่ยนกลับเป็นค่าเดิม → บันทึกอีกครั้ง
3. ตรวจทุกฟิลด์ที่แตะทั้งก่อนและหลัง

**ผลที่คาด:** ค่าที่ไม่เคยตั้ง = default ตามเอกสาร; หลัง revert ทุกฟิลด์กลับเป็นค่าเดิมถูกต้อง — ตามพื้นที่ 10 แถว 4-5 ของ [UAT-CHECKLIST](UAT-CHECKLIST.md)

## แก้ปัญหา

| อาการ | สาเหตุที่เป็นไปได้ | วิธีแก้ |
|---|---|---|
| แก้ค่าแล้ว app ไม่เปลี่ยน | app มี override ค่านั้นอยู่ | ดู `Source` ที่หน้า app — เป็น `app` ต้อง reset override หรือแก้ที่ app |
| validation error หลัง save | ค่าไม่ผ่านรูปแบบ | ค่าที่กรอกยังค้างให้แก้ — **ไม่** หมายความว่านโยบายใหม่ active แล้ว |
| หาค่า default ไม่เจอ | ยังไม่เคยตั้งค่านั้น | ดูบรรทัด "Default: …" ในหน้า settings |
| สงสัยว่าใครแก้อะไร | การเปลี่ยนแปลง admin ถูก audit | ดูหน้า **Audit** — ดู [คู่มือโมดูลขยาย §Audit และ logs](th-modules.md) |
| ตั้งค่า deployment env | ต่างจาก org settings | ดู [Configuration reference](configuration.md) |
