# uat — WT7 UAT scenario suite (payment-tester + deposit sandbox + hub)

ชุดสถานการณ์ UAT ครบ 8 สถานการณ์ตาม handoff Worktree 7
(สำเร็จ, ยอดไม่พอ, ยอดผิด, callback ซ้ำ, timeout, retry, restart,
reconciliation mismatch) รันกับ hub ท้องถิ่นจริง — SQLite + connector
Simulator + โหมด test เท่านั้น **ไม่แตะ production และไม่ใช้
production credentials**

## โครงสร้าง

| ไฟล์ | หน้าที่ |
|------|---------|
| `main.go` | ตัวขับ: boot `bin/paymux` (data dir ชั่วคราว) → first-run setup → สร้าง app/Simulator/webhook endpoint → spawn `payment-tester` + `deposit-withdraw-sandbox` → รัน scenario → เขียน `results.json` |
| `run.sh` | build `bin/paymux` (ถ้ายังไม่มี) แล้วเรียก `go run ./uat …` |
| `SCENARIOS.md` | สเปก scenario ละตัว: fixture, ขั้นตอน, expected, **actual จากรันจริง**, backend ref (`path:line`), gate |
| `fixtures/*.json` | payload คงที่ของแต่ละ scenario (amount/order_ref คงที่ ให้เทียบผลข้ามรันได้) |
| `results.json` | ผลล่าสุด machine-readable (check ละบรรทัด expected/actual/pass) |

## รัน

```bash
cd examples/payment-tester
bash uat/run.sh
# exit 0 = ผ่านทุก scenario (ล่าสุด 9/9 PASS — ดู SCENARIOS.md)
```

ต้องมี: Go (ตาม go.mod), `sqlite3` ใน PATH (สำหรับฉีด mismatch ใน UAT-08),
ไม่ต้องมี hub ภายนอก — ตัวขับ boot เองบนพอร์ตว่าง

## ขอบเขตและความปลอดภัย

- ทุกอย่างรันบน localhost: hub พอร์ตว่าง + `PAYMUX_MASTER_KEY` สุ่ม +
  test API key ที่สร้างจาก `/setup` ของ instance นั้น ๆ (จบแล้วทิ้ง data dir)
- ไม่มีการอ่าน/ส่ง key จริง, ผลลัพธ์ redact `pmx_test_sk_…` และ `whsec_…`
- สถานการณ์ UAT-08 ฉีดความผิดปกติด้วย `sqlite3` บน DB ชั่วคราวของ
  instance นั้นเท่านั้น (ข้อมูลสังเคราะห์)
- ระดับผลเป็น **local demo/sandbox** — ยังไม่ใช่ provider sandbox จริง
  หรือ UAT รวมของ production stack

## ผลล่าสุด

- `bash uat/run.sh` → **9/9 PASS, exit 0** (รันจริง 2026-12-07,
  log: `.re/round2/logs/WT7-uat-run5.log` ใน checkout หลัก)
- `go test ./...` (module payment-tester) → exit 0
  (log: `.re/round2/logs/WT7-go-test.log`)
