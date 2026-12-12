# xPay UAT environment and local demo

เอกสารเดียวที่ระบุ UAT URL มาตรฐาน — Phase 8, 9, 10, 11 อ้างเอกสารนี้เท่านั้น ห้ามกระจาย URL ไว้หลายไฟล์

**ระดับผล: staging / local demo เท่านั้น** — ใช้ test mode + connector Simulator เท่านั้น ไม่แตะระบบชำระเงินจริง

ห้ามแก้ไขแต่งตัวเลข หรือปั้นผลเทส — รายงานทุกอย่างตามคำสั่งจริง + exit code จริง

---

<a id="uat-staging"></a>
## 1. UAT environment (staging) — URL มาตรฐาน

| รายการ | ค่า |
|---|---|
| UAT URL (hub) | `http://127.0.0.1:18081` |
| Internal (metrics/pprof) | `127.0.0.1:19100` |
| Compose file | `deploy/docker-compose.staging.yml` |
| Env file | `deploy/staging.env` (gitignored — ห้ามคัดลอกค่าข้างในมาลงเอกสาร) |
| Compose project / volumes | `xpay-staging`, `xpay-staging-data`, `xpay-staging-pgdata` |

ค่าทั้งหมดคัดลอกจาก `docs/OPERATIONS-RUNBOOK.md` section 1 ([OPERATIONS-RUNBOOK.md#1-staging-isolation-env-data-ports](OPERATIONS-RUNBOOK.md#1-staging-isolation-env-data-ports)) — ห้ามแก้ค่าในตารางนี้เอง

### หลักฐาน health check (รันจริง วันที่รัน 2026-12-12)

รันจาก root ของ repo (`/Volumes/M2_1TB/xdev/xPay`):

```sh
docker compose --env-file deploy/staging.env -f deploy/docker-compose.staging.yml up -d --build
```

ผลจริง (บันทึกเท่าที่คำสั่งคืน — build ล้ม, stack เดิมยังรันอยู่):

```
#26 [build 8/8] RUN CGO_ENABLED=0 go build -trimpath ... -o /out/xpay ./cmd/xpay
#26 1.660 docs/embed.go:15:12: pattern i18n: no matching files found
#26 ERROR: process "/bin/sh -c CGO_ENABLED=0 go build ..." did not complete successfully: exit code: 1
up_exit=1
```

สถานะ: `up -d --build` **ล้มที่ build (exit 1)** — สาเหตุจริงคือ build context ไม่มี `docs/i18n/` (ไฟล์ embed `//go:embed i18n` ใน `docs/embed.go:15`) ทั้งที่มีใน working tree — ต้องสืบ `.dockerignore`/Dockerfile context ก่อนรัน `--build` รอบใหม่ ส่วน stack เดิม (image เดิม) ยังรันต่อและผ่านทั้งสอง health endpoint ด้านล่าง

```sh
curl -fsS http://127.0.0.1:18081/healthz; echo "exit=$?"
```

```
{"status":"ok"}
exit=0
```

```sh
curl -fsS http://127.0.0.1:18081/readyz; echo "exit=$?"
```

```
{"status":"ready"}
exit=0
```

สรุป: **healthz exit=0, readyz exit=0** (liveness + db/migrations/jobs/scheduler พร้อม) — ส่วนการ rebuild image ค้างเป็น BLOCKED ตามบรรทัดสถานะด้านบน ห้ามถือว่าผ่านจนกว่า `up --build` จะ exit 0

หมายเหตุ: ห้ามวางค่าจาก `deploy/staging.env` (master key / password / alert sink) ลงในเอกสารนี้ — เฉพาะชื่อไฟล์เท่านั้น

---

<a id="uat-local-demo"></a>
## 2. Local demo reproduction (hub + simulator + payment-tester)

reproduce บนเครื่องเจ้าของตาม [quickstart.md](quickstart.md) — ไม่ต้องมี staging ก็รันได้, ใช้ SQLite + test mode เท่านั้น

**1. Build:**

```sh
go build -o bin/xpay ./cmd/xpay
```

**2. Env bootstrap:**

```sh
cat > .env <<EOF
XPAY_ENV=development
XPAY_BASE_URL=http://localhost:8080
XPAY_MASTER_KEY=$(head -c32 /dev/urandom | base64)
XPAY_DEV_SKIP_2FA=true
XPAY_ALLOW_PRIVATE_WEBHOOKS=true
EOF
./bin/xpay
```

**3. First-run setup:** เปิด `http://localhost:8080/setup` ใส่ setup_code จากล็อก → รายละเอียดที่ [quickstart.md#3-first-run-setup-1-minute](quickstart.md#3-first-run-setup-1-minute)

**4. เพิ่ม simulator:** Providers → Add account → Simulator (test mode only) → [quickstart.md#4-add-the-simulator-1-minute](quickstart.md#4-add-the-simulator-1-minute)

**5. รับ webhook:** รัน receiver ตัวอย่างแล้วเพิ่ม URL `http://127.0.0.1:9000/` → [quickstart.md#5-something-to-receive-webhooks-1-minute](quickstart.md#5-something-to-receive-webhooks-1-minute)

**6. จ่ายเงิน test** (ยอด `49900` minor units = ₹499.00, มี `Idempotency-Key`):

```sh
curl -s localhost:8080/v1/payments \
  -H "Authorization: Bearer $KEY" \
  -H "Idempotency-Key: quickstart-1" \
  -H "Content-Type: application/json" \
  -d '{"amount": 49900, "currency": "INR", "order_ref": "order-1", "description": "Pro plan",
       "return_url": "https://example.com/thanks",
       "customer": {"external_ref": "u1", "name": "Asha Rao", "email": "asha@example.com",
                    "billing": {"state_code": "29", "country": "IN"}}}'
```

เปิด `checkout_url` → หน้า simulator → กด **Succeed** → รายละเอียดที่ [quickstart.md#7-make-a-payment-1-minute](quickstart.md#7-make-a-payment-1-minute)

**7. ลองเคสยาก:** ตารางปุ่ม simulator (Fail / Authorize only / Pending / Late success / Cancel) → [quickstart.md#9-try-the-awkward-cases](quickstart.md#9-try-the-awkward-cases)

**8. payment-tester:** `examples/payment-tester/` **ไม่อยู่ใน checkout นี้** — อยู่ที่ worktree `/Volumes/M2_1TB/xdev/xPay-payment-tester` (branch `feat/payment-test-app` สร้างผ่าน `scripts/worktrees.sh` row `payment-tester|feat/payment-test-app|xPay-payment-tester|examples/payment-tester/`)

```sh
cd examples/payment-tester && cp .env.example .env   # แก้ XPAY_URL=http://localhost:18080 + XPAY_API_KEY
go run .
```

หมายเหตุพอร์ต: payment-tester ใช้ `:9090`; ถ้า `127.0.0.1:8080` ถูกใช้อยู่ให้สลับ hub ไป `18080/19100` ตามคู่มือ UAT-GUIDE F12/§10.8 ([UAT-GUIDE.md](UAT-GUIDE.md))

**9. Reset:** หยุด server ด้วย Ctrl-C แล้วลบ `./data` เพื่อเริ่มใหม่ → [quickstart.md#reset-and-clean-up](quickstart.md#reset-and-clean-up)

---

*Phase: 07-uat-framework-staging · plan 01 (ENV-01, ENV-03)*
