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
| Internal (metrics/pprof) | `127.0.0.1:19101` |
| Compose file | `deploy/docker-compose.staging.yml` |
| Env file | `deploy/staging.env` (gitignored — ห้ามคัดลอกค่าข้างในมาลงเอกสาร) |
| Compose project / volumes | `xpay-staging`, `xpay-staging-data`, `xpay-staging-pgdata` |

ค่าทั้งหมดคัดลอกจาก `docs/OPERATIONS-RUNBOOK.md` section 1 ([OPERATIONS-RUNBOOK.md#1-staging-isolation-env-data-ports](OPERATIONS-RUNBOOK.md#1-staging-isolation-env-data-ports)) — ห้ามแก้ค่าในตารางนี้เอง

**ข้อยกเว้นแถว Internal (แก้ตามที่วัดได้จริง 2026-12-14):** runbook/compose ระบุ default `19100` แต่ `lsof` ขณะ staging รันชี้ว่า hub ที่ `18081` (process `paymux` xpay-thai-uat, PID 36558) ฟัง internal ที่ **`19101`** ส่วน `19100` เป็นอีก instance หนึ่ง (`xpay` PID 95988 คู่กับ hub `18080` — ไม่ใช่ตัวที่ตารางนี้อ้าง) แถว hub `18081` ในตารางจึงคู่กับ internal `19101`

วิธีวัดซ้ำ (รันจาก root ของ repo — ใช้แทนกันไม่ได้ ต้องวัดตอน stack/process รันอยู่):

```sh
lsof -nP -iTCP -sTCP:LISTEN | grep -E 'paymux|xpay'   # หา process ที่ฟัง 18081 แล้วดูคู่ internal ของมัน
curl -fsS http://127.0.0.1:19101/metrics >/dev/null; echo "exit=$?"   # ต้อง exit 0
```

ผลจริงวันที่วัด 2026-12-14:

```
paymux    36558 ... TCP 127.0.0.1:18081 (LISTEN)
paymux    36558 ... TCP 127.0.0.1:19101 (LISTEN)
xpay      95988 ... TCP 127.0.0.1:18080 (LISTEN)
xpay      95988 ... TCP 127.0.0.1:19100 (LISTEN)
curl -fsS http://127.0.0.1:19101/metrics  → exit=0 (HTTP 200, 8928 bytes)
```

หมายเหตุ: ค่า `19100` ใน `docs/OPERATIONS-RUNBOOK.md` ยังเป็นค่า default ของ compose (`XPAY_STAGING_INTERNAL_PORT` ใน `deploy/docker-compose.staging.yml`) — ถ้าค่า envใน `deploy/staging.env` (gitignored) หรือตัว process ถูกรีเทสแล้ว ให้วัดซ้ำด้วยคำสั่งด้านบนแล้วอัปเดตแถวนี้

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

สรุป รอบ 2026-12-12: **healthz exit=0, readyz exit=0** (liveness + db/migrations/jobs/scheduler พร้อม) — ส่วนการ rebuild image ตอนนั้นค้างเป็น BLOCKED (ห้ามถือว่าผ่านจนกว่า `up --build` จะ exit 0) — ปิดแล้วในรอบ 2026-12-14 ด้านล่าง

หมายเหตุ: ห้ามวางค่าจาก `deploy/staging.env` (master key / password / alert sink) ลงในเอกสารนี้ — เฉพาะชื่อไฟล์เท่านั้น

### รีรัน rebuild (2026-12-14) — `up --build` exit 0

แก้ 2 จุดใน repo ก่อนรัน (อนุมัติโดยเจ้าของในงาน `staging-rebuild-i18n`):

1. `deploy/docker/Dockerfile.dockerignore` เพิ่ม `!docs/i18n` + `!docs/i18n/**` ต่อจาก `docs/*` / `!docs/embed.go` / `!docs/openapi.yaml` — สาเหตุของ `docs/embed.go:15` embed ล้มตามบันทึกด้านบน (build context ไม่มี `docs/i18n/`)
2. `deploy/docker/Dockerfile` เปลี่ยน pin base image เป็น `golang:1.27.5@sha256:69a66737734b5ce5a8fd0d5f4a6f2cfa052d4c5771d9617947b0603680551deb` (`ARG GO_VERSION=1.27.5`) — digest เดิมเป็น go1.27.4 + `GOTOOLCHAIN=local` แต่ `go.mod:3` ต้องการ `go 1.27.5` (บันทึกไว้ที่ [UAT-GATE-RUNS.md](UAT-GATE-RUNS.md)); เลือก pin digest ตาม convention ของ Dockerfile แทน `GOTOOLCHAIN=auto` เพราะไม่พึ่ง network ตอน build

รันจาก root ของ repo:

```sh
docker compose --env-file deploy/staging.env -f deploy/docker-compose.staging.yml up -d --build; echo "up_exit=$?"
```

ผลจริง (บันทึกเท่าที่คำสั่งคืน):

```
#23 [build 4/8] RUN go mod download
#23 DONE 12.5s
#27 [build 8/8] RUN CGO_ENABLED=0 go build ... -o /out/xpay ./cmd/xpay
#27 DONE 29.2s
 Image xpay:staging Built
 Container xpay-staging-hub-1 Recreate
 Container xpay-staging-hub-1 Recreated
 Container xpay-staging-hub-1 Started
up_exit=0
```

`[build 8/8]` คือ step เดิมที่เคยล้มด้วย `docs/embed.go:15:12: pattern i18n: no matching files found` — **ผ่านแล้ว** (พิสูจน์เพิ่ม: context probe ด้วย ignore file จริง → `docs/i18n/` ครบ 6 ไฟล์; image ใหม่ `sha256:4d1b65eb…` แทนที่ `sha256:96965b71…` — `docker inspect xpay-staging-hub-1` ยืนยัน `imageID=sha256:4d1b65eb…`)

health หลัง image ใหม่ (รันจริง 2026-12-14):

```sh
curl -fsS http://127.0.0.1:18081/healthz; echo "exit=$?"
curl -fsS http://127.0.0.1:18081/readyz; echo "exit=$?"
curl -fsS http://127.0.0.1:18082/healthz; echo "exit=$?"
curl -fsS http://127.0.0.1:18082/readyz; echo "exit=$?"
```

```
{"status":"ok"}
exit=0
{"status":"ready"}
exit=0
{"status":"ok"}
exit=0
{"status":"ready"}
exit=0
```

สรุป: **up_exit=0, healthz/readyz exit=0 ทั้ง 4 ครั้ง** — 18082 คือ port จริงของ container staging รอบนี้ (`XPAY_STAGING_PORT` ใน `deploy/staging.env`, gitignored); 18081 ถูก host process ยึด (`lsof -nP -iTCP:18081 -sTCP:LISTEN` → `paymux` PID 36558 ตามที่ UAT-GATE-RUNS.md บันทึก) จึงไม่ใช่ container ตัวนี้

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
