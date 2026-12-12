# คู่มือไทย: ผู้ให้บริการและเส้นทาง (Providers / routing)

สรุปการจัดการผู้ให้บริการและเส้นทางภาษาไทย สำหรับพื้นที่ **Providers / routing** ของ [UAT-CHECKLIST](UAT-CHECKLIST.md) — ขั้นตอน → ผลที่คาด → วิธีแก้ปัญหา

เอกสารต้นฉบับภาษาอังกฤษ: [Dashboard §Provider accounts](dashboard.md#provider-accounts), [Payments §Routing hierarchy](payments.md#routing-hierarchy), [Connector capabilities](capabilities.md)

## เพิ่มบัญชีผู้ให้บริการ

1. เปิด **Providers** → **Add account**
2. เลือก connector, โหมด (test/live), สกุลเงิน และ purpose ที่รองรับ แล้วกรอกข้อมูลตาม connector
3. ผูกบัญชีกับแอปที่จะใช้ — บัญชีที่มีในองค์กร **ไม่** หมายความว่าทุกแอปใช้ได้ ต้อง link กับแอปก่อน
4. สำหรับทดสอบเริ่มต้น: เลือก **Simulator (test mode only)** — ไม่ต้องตั้งค่าอะไรเพิ่ม

**ผลที่คาด:** บัญชีถูกสร้างใน test mode พร้อมใช้ — ตามพื้นที่ 9 แถว 1 ของ [UAT-CHECKLIST](UAT-CHECKLIST.md)

## ตรวจ capability matrix

1. เปิด [Capability matrix](capabilities.md) ดูว่า connector แต่ละตัว declare อะไรบ้าง (สร้างจากโค้ด connector โดยอัตโนมัติ)
2. ตรวจความสอดคล้องของ repo:
   ```sh
   go run ./scripts/capmatrix -check
   ```

**ผลที่คาด:** matrix ตรงกับที่ connector declare (exit 0) — ตามพื้นที่ 9 แถว 2

## ตั้ง routing rule

1. เปิด **Settings → Routing** สร้าง rule — เงื่อนไขมี: currency, country, amount, purpose, metadata
2. เรียงลำดับ targets เป็น connector/account ที่ต้องการ (หรือ action **Reject** พร้อมข้อความ)
3. ลำดับการประเมิน: rule ระดับแอป → ระดับองค์กร → catch-all ขององค์กร
4. ใช้ **route tester** ในหน้า settings ทดสอบก่อนเปลี่ยน traffic จริง
5. target ต้องมีคุณสมบัติครบ: ผูกกับ app, ตรงโหมด, เปิดใช้กับสกุลเงิน/purpose นั้น, ผ่าน account health — ระบุชื่อ connector อย่างเดียว **ไม่** สร้างบัญชีให้เอง

**ผลที่คาด:** payment เลือก route ตาม rule — ตามพื้นที่ 9 แถว 3 ของ [UAT-CHECKLIST](UAT-CHECKLIST.md)

## ปฏิเสธเส้นทาง

1. ตั้ง rule เป็น action **Reject** พร้อมข้อความ เช่น "INR payments are not available right now."
2. สร้าง payment ที่เข้าเกณฑ์ rule นั้น

**ผลที่คาด:** ได้ `422` เช่น `currency_not_accepted` พร้อมข้อความ และ **ไม่มี** payment ค้างครึ่งทาง — ตามพื้นที่ 9 แถว 4; ไม่มี route เลย → `422 no_route`

## fallback

1. ตั้ง rule ให้ primary target ไม่มีสิทธิ์/ไม่มีบัญชี (เช่น ระบุ connector ที่ไม่ได้ผูก app)
2. สร้าง payment แล้วดู attempt

**ผลที่คาด:** target ถัดไปที่ผ่านเงื่อนไขถูกเลือกอัตโนมัติและ payment ดำเนินต่อได้ — ตามพื้นที่ 9 แถว 5 ของ [UAT-CHECKLIST](UAT-CHECKLIST.md); ในโหมด test ถ้าไม่มี rule เลย payment จะไปบัญชี simulator ที่ผูก app

## แก้ปัญหา

| อาการ | สาเหตุที่เป็นไปได้ | วิธีแก้ |
|---|---|---|
| `422 no_route` | target ไม่ผ่านคุณสมบัติ (ไม่ได้ผูก app / ผิดโหมด / สกุลเงิน / purpose) | ตรวจบัญชีในหน้า provider + เงื่อนไข rule ด้วย route tester |
| `422 currency_not_accepted` | rule Reject ทำงาน | ตั้งใจใช้ หรือแก้ rule ถ้าไม่ใช่ |
| เลือก connector ผิดตัว | ลำดับ targets หรือ catch-all | ตรวจ rule ระดับแอปก่อนระดับองค์กร |
| ต้องการเพิ่ม connector ใหม่ | เขียน connector เอง | ดู [Connector development](connectors.md) |
| สงสัยว่า connector ทำอะไรได้บ้าง | ดู matrix | ดู [Provider capabilities](capabilities.md) และ [Provider verification](provider-verification.md) |
