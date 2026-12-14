# รัน QA notebook 13 ชุดในรอบเดียว

- เปิด xPay Thai Test แบบ loopback/SQLite จาก submodule pin ของ candidate ใช้ app Test, PromptPay fixture และไฟล์ test key ชั่วคราว
- รันโน้ตบุ๊กที่อัปเดตจาก kernel ใหม่ตามลำดับ 01–13 เก็บผลจริงในไดเรกทอรีรอบเดียว และตรวจการจำลองยืนยันของชุด 13 ก่อนปิด Hub
- อัปเดตรายงานและคู่มือด้วย exit code และลิงก์ log จากรอบนี้ เก็บผลรอบก่อนให้ตรวจย้อนหลังได้
