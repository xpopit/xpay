# คู่มือไทย: ตั้งค่าและเริ่มต้น (Setup / first-run)

สรุปวิธีใช้งานภาษาไทยสำหรับพื้นที่ **Setup / first-run** ของ xPay — ขั้นตอน → ผลที่คาด → วิธีแก้ปัญหา ตามแนว quickstart ใช้คู่กับตารางตรวจสอบพื้นที่ 1 ใน [UAT-CHECKLIST](UAT-CHECKLIST.md)

เอกสารต้นฉบับภาษาอังกฤษ: [Installation](installation.md), [Quickstart](quickstart.md), [Dashboard operations](dashboard.md)

## ติดตั้งและสร้างโปรแกรม

1. ตรวจสอบว่ามี Go toolchain พร้อม แล้ว build จาก source ใน repo:
   ```sh
   go build -o bin/xpay ./cmd/xpay
   ```
2. ตรวจเวอร์ชันของ binary ที่ได้:
   ```sh
   ./bin/xpay version
   ```
3. เริ่ม hub (ค่าเริ่มต้น SQLite เหมาะกับ demo) แล้วเปิด `http://localhost:8080/`
4. ยืนยันว่า hub ตอบสุขภาพ:
   ```sh
   curl -fsS localhost:8080/healthz    # {"status":"ok"}
   curl -fsS localhost:8080/readyz     # {"status":"ready"}
   ```

**ผลที่คาด:** build ผ่าน exit 0, `version` แสดง `xpay dev`, `/healthz` ตอบ `{"status":"ok"}` — หน้าแรกหรือ redirect อย่างเดียว **ไม่** ถือว่าติดตั้งสำเร็จ ต้องผ่านข้อ 4 ทั้งหมดตาม [Installation §Confirm a working installation](installation.md#confirm-a-working-installation)

## ตั้งค่าครั้งแรก

1. เปิด `http://localhost:8080/setup` (hub ที่ยังไม่เคยตั้งค่าจะ redirect หน้าแรกมาที่นี่)
2. หยิบ **setup code** จากบันทึก (log) ของ hub ตอนเริ่มระบบ แล้วกรอกในหน้า setup
3. กรอกอีเมลผู้ดูแล, รหัสผ่านอย่างน้อย 12 ตัวอักษร, ชื่อองค์กร และชื่อแอป เช่น "My Shop"
4. หน้าถัดไปแสดง **API key ให้คัดลอกครั้งเดียว** — ระบบสร้างแอปคู่กัน: app จริง (live) กับ app ทดสอบ (slug ลงท้าย `-test`) คนละ id เก็บ key ของ app **ทดสอบ** ไว้ในตัวแปรเชลล์ (ห้าม commit ลง repo)
5. ระบบพาเข้า dashboard ที่ `/dashboard/` แล้ว

**ผลที่คาด:** `POST /setup` ตอบ 200 "Setup complete", เข้า dashboard ได้ทันที, มี API key ของ app ทดสอบสำหรับเรียก `/v1` — ยืนยันผลจริงด้วย `GET /healthz` + ล็อกอินสำเร็จ ไม่ใช่แค่ redirect

## สร้างแอปแรกและเก็บ API key

1. ใน dashboard เปิดแท็บ **Apps and keys** แล้วสร้างแอป (หรือใช้แอปที่ wizard สร้างให้)
2. แต่ละแอปมีคู่ live/test — คีย์, webhook endpoint, บัญชีผู้ให้บริการ และรายการทั้งหมดแยกกันตามโหมด ไม่มีทางเผลอแตะข้อมูลจริงจากโหมดทดสอบ
3. สร้าง key ใหม่พร้อม scope ที่จำเป็นน้อยที่สุด แล้ว **คัดลอกทันทีที่แสดง** — ดูคีย์ย้อนหลังไม่ได้ภายหลัง

**ผลที่คาด:** เห็นแอป + key ในรายการ (ตามพื้นที่ 3 ของ [UAT-CHECKLIST](UAT-CHECKLIST.md)); `GET /v1/payments` ด้วย key ของ app หนึ่งเห็นเฉพาะข้อมูลของ app นั้น

## เพิ่มบัญชี Simulator

1. เปิด **Providers** → **Add account**
2. เลือก connector **Simulator (test mode only)** ตั้งชื่อ เช่น "Simulator" ผูกกับ app ทดสอบ แล้วบันทึก — ไม่ต้องตั้งค่าอะไรเพิ่ม
3. ในโหมด test ไม่จำเป็นต้องมี routing rule: payment ที่ไม่มี rule จะไปบัญชี simulator ที่ผูกกับ app อยู่แล้ว

**ผลที่คาด:** บัญชี `mode=test` สร้างสำเร็จ พร้อมรับ payment ทันที — Simulator สร้างในโหมด live ไม่ได้ (ระบบปฏิเสธ) ตาม [Quickstart §4](quickstart.md#4-add-the-simulator-1-minute)

## แก้ปัญหา

| อาการ | สาเหตุที่เป็นไปได้ | วิธีแก้ |
|---|---|---|
| หน้า `/setup` ถาม setup code แต่หาไม่เจอ | ดูผิด log หรือ hub รีสตาร์ทแล้ว | อ่าน log ของ process hub ตอนเริ่มระบบใหม่ หาค่า setup code ช่วง first-run |
| build ล้มเหลว | Go เวอร์ชันเก่าหรือทำงานผิด directory | ตรวจ `go version` และรันคำสั่งจาก root ของ repo |
| `/healthz` ไม่ตอบ / connection refused | hub ยังไม่เริ่มหรือพอร์ตถูกใช้ไป | ดู log ตอน start, ตรวจพอร์ตที่ฟังอยู่ |
| เข้า dashboard แล้วเห็นคนละข้อมูล | ล็อกอินคนละ instance | ใช้คนละโปรไฟล์เบราว์เซอร์ต่อ instance และตรวจ URL ที่เปิด |
| หา key ไม่เจอภายหลัง | key แสดงครั้งเดียวตอนสร้าง | สร้าง key ใหม่ในแท็บ Keys แล้วคัดลอกทันที; key เก่าที่ยังไม่ revoke ใช้ต่อได้ |

ดูภาพรวมการแก้ปัญหาเพิ่มที่ [Troubleshooting](troubleshooting.md)
