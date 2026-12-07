# เว็บทดสอบชำระเงิน PromptPay

เว็บแอปนี้สร้างรายการ THB ผ่าน Paymux Thai แล้วเปิดหน้า Hosted Checkout สำหรับ QR ผู้ใช้ตรวจสถานะล่าสุดจาก Hub ได้ด้วยลิงก์ของรายการ ใช้ข้อมูลและ QR จำลองสำหรับการทดสอบ

ตั้งค่าแอปใน Paymux Thai โหมด **Test** ให้ใช้ Hosted Checkout และเปิดใช้ผู้ให้บริการ **Thai Payment · PromptPay** สำหรับ THB ตั้งค่าเลขผู้รับจำลองและสร้าง API key ที่มีสิทธิ์ `payments:write` บันทึก key ลงในไฟล์ที่อ่านได้เฉพาะโปรเซสของเว็บแอป

รันจากโฟลเดอร์หลักของ xPay โดยแทนค่าพาธไฟล์ key และ origin ให้ตรงกับระบบ

```sh
PAYMUX_API_ORIGIN=https://10.252.1.2:8081 \
PAYMUX_CHECKOUT_ORIGIN=https://10.252.1.2:8081 \
PAYMUX_TEST_KEY_FILE=/path/to/test-key \
go run ./examples/promptpay-checkout
```

เปิด [http://127.0.0.1:8061](http://127.0.0.1:8061) ถ้า Hub ใช้ใบรับรองแบบ self-signed ให้เพิ่มใบรับรองลงใน trust store ของเครื่องที่รันแอป ใต้ Docker สามารถตั้ง `PAYMUX_API_ORIGIN` เป็น origin ภายในเครือข่าย Docker และคง `PAYMUX_CHECKOUT_ORIGIN` เป็น HTTPS ภายนอกสำหรับเบราว์เซอร์

สถานะหลังสร้าง QR อาจยังรอชำระ ให้ตรวจสถานะจาก Hub หลังจำลองการยืนยันรายการจาก Dashboard ของ Paymux Thai
