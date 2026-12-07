# payment-tester

แอป merchant เล็ก ๆ สำหรับทดสอบ payment บน xPay (test mode + simulator)

## โครง (MVVC)

| ชั้น | path |
|------|------|
| Model | `internal/model` |
| View | `internal/view` (+ templates) |
| Controller | `internal/controller` |
| Service / hub client | `internal/service` |
| Config | `internal/config` |

ไม่มี DB ของตัวเอง — คุยกับ hub ผ่าน Go SDK โดยตรง

## ก่อนรัน

1. รัน xPay hub ที่ `http://localhost:8080`
2. มี test API key (`pmx_test_sk_...`) และผูก **Simulator** กับ test app
3. คัดลอก env:

```bash
cd examples/payment-tester
cp .env.example .env
# ใส่ PAYMUX_API_KEY
```

## รัน

จาก worktree นี้:

```bash
cd examples/payment-tester
go run .
```

เปิด http://127.0.0.1:9090

## โฟลว์

1. กรอกจำนวน → สร้าง `POST /v1/payments`
2. Redirect ไป `checkout_url` (simulator)
3. กด Succeed บน simulator
4. กลับมาที่ `/return` แล้วดึงสถานะจริงด้วย `GET /v1/payments/{id}`
5. จากหน้ารายละเอียดสามารถสร้าง refund ได้

## Worktree

แอปนี้อยู่บน branch `feat/payment-test-app` ใน worktree แยก:

```text
/Volumes/M2_1TB/xdev/xPay-payment-tester
```

worktree หลัก (`xPay`) ยังอยู่ที่ `main` สำหรับงานอื่น
