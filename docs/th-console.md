# คู่มือไทย: แดชบอร์ดผู้ดำเนินงาน (Operator console)

สรุปวิธีใช้ dashboard ภาษาไทยสำหรับพื้นที่ **Operator console** ของ [UAT-CHECKLIST](UAT-CHECKLIST.md) (รวมบรรทัด "login แล้วตรวจหน้า dashboard" ในพื้นที่ 1) — ขั้นตอน → ผลที่คาด → วิธีแก้ปัญหา

เอกสารต้นฉบับภาษาอังกฤษ: [Dashboard operations](dashboard.md)

## เข้าสู่ระบบและเซสชัน

1. เปิด `http://localhost:8080/dashboard/` แล้วเข้าสู่ระบบด้วยอีเมล + รหัสผ่านที่ตั้งตอน first-run (อาจต้องกรอก TOTP ถ้าเปิดไว้)
2. ติ๊ก **Remember me for 30 days** ถ้าต้องการอยู่นาน — ค่าเริ่มต้น: ไม่อยู่นานถ้าไม่ใช้ 12 ชั่วโมง หรือสูงสุด 7 วัน
3. ตรวจ **Your sessions** ที่หัวจอกเพื่อดูว่าล็อกอินจากที่ไหนบ้าง และกด sign out รายตัวหรือ "sign out all other sessions" ได้
4. หลังเข้าระบบ ตรวจโหมด (test/live) ที่มุมบนก่อนทำอะไรเสมอ

**ผลที่คาด:** เข้า `/dashboard/` สำเร็จ เห็นเมนูตามสิทธิ์ของ role — ตามพื้นที่ 3 แถว 1 ของ [UAT-CHECKLIST](UAT-CHECKLIST.md)

## เมนูและบทบาท

| บทบาท | สิทธิ์โดยย่อ |
|---|---|
| Viewer | อ่าน payments, refunds, settings |
| Operator | ของ Viewer + ปฏิบัติการ: ยกเลิก/คืนเงิน, จัดการ dispute, replay, reissue invoice |
| Admin | ตั้งค่าระบบ, จัดการ app/key/provider, payouts, users, roles, audit |

- เมนูแบ่งกลุ่ม: payment operations, billing, integration configuration, administration — หน้าและการกระทำที่เห็นขึ้นกับ role
- action ที่ถูกซ่อน **ไม่** หมายความว่าเรียก URL ตรง ๆ ได้ — server ตรวจสิทธิ์ทุก write
- scope ของ API key เป็นคนละชั้นกับ role ของ dashboard

**ผลที่คาด:** เห็นเมนู Workspace / Connections / Administration ครบ และ action ตรงตาม role — ตามพื้นที่ 3 แถว 1

## ติดตาม payment

1. ค้น payment ด้วย payment ID หรือ order reference จากหน้า **Payments**
2. หน้ารายละเอียดแสดงทุกอย่างในจอเดียว — สิ่งที่ต้องดู:
   - **Timeline**: ทุกขั้นตอนเรียงตามเวลา (created, checkout, แต่ละ attempt, review, refund ใครทำ)
   - **Webhooks**: event ที่ส่งไปและผลแต่ละ endpoint — ตัวที่ล้มเปิดให้ **Retry** / **Redeliver to all**
   - **Money**: ยอด, ค่าธรรมเนียม provider, net, ยอดที่ refund แล้ว
   - **Customer / Risk**: ข้อมูลลูกค้าและผลตรวจของ attempt ล่าสุด
3. ปุ่มบนหัวหน้าจอ: **Refund**, **Sync from provider**, **Send status webhook** และปุ่มตามสถานะ (Approve/Reject เมื่อถูก hold, **Tag as fraud**)
4. รายการ simulator มี **Test tools** สำหรับจำลองสถานะ

**ผลที่คาด:** เห็น attempt, ledger entries, events และ webhook deliveries ครบของรายการนั้น — ตามพื้นที่ 3 แถว 2 ของ [UAT-CHECKLIST](UAT-CHECKLIST.md)

## แท็บ Apps and keys

1. เปิดแท็บ **Apps and keys** ตรวจรายการแอปและคีย์ที่สร้างไว้ตรงกับที่ตั้งใจ
2. สร้าง/เพิกถอนคีย์ ตั้ง scope และดู last used ได้ที่นี่ (รายละเอียดที่ [คู่มือแอปและคีย์ API](th-apps.md))
3. สลับโหมดบนหน้าแอปจะเปิด "ฝาแฝด" ของอีกโหมด — settings/branding/tax profile เริ่มจากสำเนาแต่แก้แยกกัน

**ผลที่คาด:** เห็นแอป + key ตรงตามที่สร้างในพื้นที่ 1 — ตามพื้นที่ 3 แถว 3

## แก้ปัญหา

| อาการ | สาเหตุที่เป็นไปได้ | วิธีแก้ |
|---|---|---|
| เข้าสู่ระบบไม่ได้ / TOTP ไม่ผ่าน | รหัสผ่านผิดหรือ authenticator ไม่ตรง | ตรวจรหัสผ่าน, ใช้รหัสสำรอง/ผู้ดูแล reset; การเปลี่ยนรหัสผ่านจบเซสชันทุกอัน |
| เห็นปุ่ม/เมนูน้อยกว่าที่คาด | role ของบัญชีนั้น | ให้ admin ตรวจ role ที่หน้า Users |
| รายการ payments ว่างเปล่า | อยู่ผิดโหมดหรือผิด app | สลับโหมด test/live และตรวจว่าดู app ที่ถูกต้อง |
| action ถูกปฏิเสธ 403 | ไม่มีสิทธิ์ใน action นั้น | ตรวจ role/custom role actions — ดู [Access control](access-control.md) |
| การเขียนล้มเหลวหลังกด (browser error) | network ไม่แน่นใจว่าบันทึกหรือยัง | รีเฟรชแล้วตรวจผลก่อนกดซ้ำ — ดู [Browser errors and uncertain writes](dashboard.md#browser-errors-and-uncertain-writes) |
