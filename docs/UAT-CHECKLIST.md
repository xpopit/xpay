<a id="uat-checklist"></a>
# xPay UAT checklist inventory (ชุดตรวจสอบ UAT)

เอกสารนี้คือ backbone ของ Phase 8-9 — ทุกพื้นที่ของ xPay ต้องมีรายการตรวจสอบพร้อมคอลัมน์หลักฐาน

- สภาพแวดล้อม UAT และ URL มาตรฐาน: [UAT-ENV.md](UAT-ENV.md)
- ผลรัน gate อัตโนมัติ: ดูไฟล์ UAT-GATE-RUNS.md ในโฟลเดอร์ `docs/` (ยังไม่ลิงก์จากเอกสารนี้ — จะเพิ่มลิงก์ใน plan 07-04)

---

## เงื่อนไขและข้อห้าม

**ระดับผล: staging / local demo เท่านั้น** — ใช้ test mode + connector Simulator เท่านั้น ไม่แตะระบบชำระเงินจริง

ห้ามแก้ไขแต่งตัวเลข หรือปั้นผลเทส — รายงานทุกอย่างตามคำสั่งจริง + exit code จริง

ไม่มีหลักฐาน → เขียน "ไม่มีหลักฐาน" หรือ "ยังไม่รัน" ตรง ๆ ไม่เดา ไม่เติมตัวเลข

---

## วิธีใช้ตาราง

| ขั้น | รายการ | ผลที่ควรเห็น | หลักฐาน/สถานะ | คู่มือ |
|---|---|---|---|---|
| ตัวอย่าง (ไม่ใช่แถวตรวจสอบ) | เปิด hub ครั้งแรกและทำ setup wizard | ตั้งค่าสำเร็จ เข้า dashboard ได้ | ยังไม่รัน (Phase 8) | [quickstart §3](quickstart.md#3-first-run-setup-1-minute) |

- คอลัมน์ **หลักฐาน/สถานะ** เริ่มต้นเป็น `ยังไม่รัน (Phase 8)` ทุกแถว — เติมผลจริงเฉพาะตอนรันใน Phase 8 เท่านั้น ห้ามใส่ PASS ก่อนรันจริง
- คอลัมน์ **คู่มือ** ลิงก์เอกสาร usage ที่มีจริงใน repo เท่านั้น (ส่วนคู่มือไทยของแต่ละพื้นที่ จะถูกเพิ่ม/สลับใน Phase 10)
- หลักฐาน (UAT-GUIDE §8.2): ทุกชุดที่รันต้องมี (1) คำสั่งจริง copy-paste ได้ (2) exit code จริง (3) output/สรุปจริง (4) path ของ log

---

<a id="uat-setup"></a>
## 1. Setup / first-run

| ขั้น | รายการ | ผลที่ควรเห็น | หลักฐาน/สถานะ | คู่มือ |
|---|---|---|---|---|
| 1 | เปิด hub ครั้งแรกและทำ first-run setup | ตั้งค่าสำเร็จ เข้า dashboard ได้ | ยังไม่รัน (Phase 8) | [quickstart §3](quickstart.md#3-first-run-setup-1-minute) |
| 2 | build/ติดตั้งตาม installation แล้วยืนยันว่า hub ทำงาน | ได้ binary และยืนยัน working installation ผ่านตามขั้นตอน | ยังไม่รัน (Phase 8) | [installation](installation.md) |
| 3 | สร้าง app แรกจากแท็บ Apps and keys ใน dashboard | สร้างแอปสำเร็จ และเห็น API key สำหรับเรียก `/v1` | ยังไม่รัน (Phase 8) | [dashboard §Applications and keys](dashboard.md#applications-and-keys) |
| 4 | เพิ่ม provider ชนิด Simulator (test mode) แล้วเชื่อมกับ app แรก | บัญชี simulator ถูกสร้างใน test mode โดยไม่ต้องตั้งค่าเพิ่ม | ยังไม่รัน (Phase 8) | [quickstart §4](quickstart.md#4-add-the-simulator-1-minute) |
| 5 | login แล้วตรวจหน้า dashboard หลังเข้าสู่ระบบ | เห็น navigation/roles ตามสิทธิ์ของบัญชีที่ login | ยังไม่รัน (Phase 8) | [dashboard §Navigation and roles](dashboard.md#navigation-and-roles) |

---

<a id="uat-api-v1"></a>
## 2. API /v1

| ขั้น | รายการ | ผลที่ควรเห็น | หลักฐาน/สถานะ | คู่มือ |
|---|---|---|---|---|
| 1 | สร้าง API key แล้วเรียก `GET /v1/payments` ด้วย Bearer | ได้ JSON รายการ payments ตามรูปแบบในเอกสาร | ยังไม่รัน (Phase 8) | [api-guide §Authenticate](api-guide.md#authenticate-from-your-backend) |
| 2 | สร้าง payment ด้วย `POST /v1/payments` + `Idempotency-Key` (ยอดเป็น minor units) | ได้ payment ใหม่พร้อม `checkout_url` และยอดถูกต้อง (เช่น 49900 = 499.00) | ยังไม่รัน (Phase 8) | [api-guide §Create a payment](api-guide.md#create-a-payment) |
| 3 | เรียกซ้ำด้วย `Idempotency-Key` เดิมแล้วได้ผลเดิม (idempotency) | ไม่สร้าง payment ซ้ำ และได้คำตอบชุดเดิม | ยังไม่รัน (Phase 8) | [api-guide §Retry writes idempotently](api-guide.md#retry-writes-idempotently) |
| 4 | เรียก API โดยไม่มี scope ที่จำเป็น | ได้ error shape ตามเอกสารพร้อมสถานะ 403 | ยังไม่รัน (Phase 8) | [api-guide §Errors and rate limits](api-guide.md#errors-and-rate-limits) |

---

<a id="uat-console"></a>
## 3. Operator console (dashboard)

| ขั้น | รายการ | ผลที่ควรเห็น | หลักฐาน/สถานะ | คู่มือ |
|---|---|---|---|---|
| 1 | login แล้วตรวจ Navigation/roles | เห็นเมนูและหน้าตามสิทธิ์ของ role ที่ใช้ | ยังไม่รัน (Phase 8) | [dashboard §Navigation and roles](dashboard.md#navigation-and-roles) |
| 2 | เปิดรายการ payments แล้ว trace 1 รายการ | เห็น attempt, ledger entries, events และ webhook deliveries ครบของรายการนั้น | ยังไม่รัน (Phase 8) | [dashboard §Trace a payment](dashboard.md#trace-a-payment) |
| 3 | ตรวจแท็บ Apps and keys | เห็นรายการ app และ key ที่สร้างไว้ตรงตามที่ทำในพื้นที่ 1 | ยังไม่รัน (Phase 8) | [dashboard §Applications and keys](dashboard.md#applications-and-keys) |
| 4 | ตรวจ Settings and inheritance | เห็นค่าที่สืบทอดจาก org ลงมาถึง app ตามที่เอกสารอธิบาย | ยังไม่รัน (Phase 8) | [dashboard §Settings and inheritance](dashboard.md#settings-and-inheritance) |
