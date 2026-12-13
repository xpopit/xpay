# xPay UAT — เดโมฝาก–ถอนและคู่มือ QA

- [ผู้ทดสอบ · เปิดเดโมฝาก–ถอน](#user-demo)
- [ทีม QA · ชุดทดสอบ 13 ชุด](#qa-suite)

<a id="user-demo"></a>
## สำหรับผู้ทดสอบ · เปิดเดโมฝาก–ถอน

เดโมนี้รันบนเครื่องของคุณ ใช้ยอดเงินจำลอง มีประวัติรายการระหว่างเปิดโปรแกรม และเริ่มใหม่ที่ยอด 0.00 บาทเมื่อปิดแล้วเปิดอีกครั้ง ใช้ Go กับเบราว์เซอร์ก็พอ เปิดเดโมได้โดยไม่ต้องมีบัญชี, API key, Docker หรือ submodule xPay Thai

### 1. รับไฟล์เดโมและเตรียมเครื่อง

1. รับไฟล์ `xpay-deposit-withdraw-758cc031.zip` จากผู้ประสานงาน UAT แล้วแตก ZIP จะได้โฟลเดอร์ `xpay-deposit-withdraw-758cc031` ที่มี `go.mod` และ `examples/` ไฟล์นี้มาจาก candidate `r2-usable` commit `758cc0312a79a5b76ff17786666ba3bc20860e7e`
2. ติดตั้ง Go 1.27.4 จาก [หน้าดาวน์โหลด Go](https://go.dev/dl/) แล้วเปิด Terminal (macOS/Linux) หรือ PowerShell (Windows) ในโฟลเดอร์ที่แตก ZIP
3. รัน `go version` ควรเห็น `go1.27.4` ถ้าหาคำสั่ง `go` ไม่เจอ ให้เปิด Terminal ใหม่หลังติดตั้ง

### 2. เปิดเดโม

จากโฟลเดอร์ที่มี `go.mod` ให้รัน

```sh
go run ./examples/deposit-withdraw-sandbox
```

เปิด [http://127.0.0.1:8060](http://127.0.0.1:8060) ในเบราว์เซอร์บนเครื่องเดียวกัน หน้า **ทดสอบฝาก–ถอน** ควรแสดงยอดเริ่มต้น **0.00 บาท** เปิด Terminal ค้างไว้ขณะทดสอบ หากขึ้น `address already in use` ให้ใช้ `go run ./examples/deposit-withdraw-sandbox -port 8061` แล้วเปิด [http://127.0.0.1:8061](http://127.0.0.1:8061)

### 3. ลองทำรายการและเทียบผล

ทำตามลำดับจากยอดเริ่มต้น 0.00 บาท ทุกครั้งให้เลือกประเภท กรอก **จำนวนเงิน (บาท)** แล้วกด **บันทึกรายการทดสอบ**

| ขั้น | รายการ | ผลที่ควรเห็น |
|---|---|---|
| 1 | เลือก **ฝาก** แล้วกรอก `100` | รายการฝากสำเร็จ ยอดคงเหลือ **100.00 บาท** |
| 2 | เลือก **ถอน** แล้วกรอก `250` | รายการถอนถูกปฏิเสธด้วยข้อความ **ยอดเงินไม่เพียงพอ** ยอดคงเหลือ **100.00 บาท** |
| 3 | เลือก **ถอน** แล้วกรอก `50` | รายการถอนสำเร็จ ยอดคงเหลือ **50.00 บาท** |

หากผลต่างจากตาราง ให้ส่งขั้นที่พบ ผลที่เห็น และภาพหน้าจอให้ผู้ประสานงาน UAT เมื่อทดสอบเสร็จกด **Ctrl+C** ใน Terminal เพื่อปิดเดโม

### สำหรับผู้ประสานงาน · เตรียม ZIP จาก candidate

รันจาก checkout ที่มี commit ด้านล่าง แล้วส่ง ZIP พร้อมลิงก์คู่มือนี้ให้ผู้ทดสอบ คำสั่งเลือกเฉพาะไฟล์ที่อยู่ใน commit และจำเป็นกับเดโม ถ้า Git แจ้งว่าหา commit ไม่พบ ให้ขอ ZIP จากผู้ที่มี checkout ของ candidate

```sh
git archive --format=zip --prefix=xpay-deposit-withdraw-758cc031/ \
  --output=xpay-deposit-withdraw-758cc031.zip \
  758cc0312a79a5b76ff17786666ba3bc20860e7e \
  LICENSE go.mod go.sum examples/deposit-withdraw-sandbox
```

---

<a id="qa-suite"></a>
## สำหรับทีม QA · ชุดทดสอบ 13 ชุด

ส่วนนี้เก็บขั้นตอนรันและหลักฐานของ QA บน Local Demo/Sandbox ใช้ candidate เต็มและสภาพแวดล้อมตาม §2 เดโมสำหรับผู้ทดสอบด้านบนใช้เฉพาะโปรแกรมฝาก–ถอนที่อธิบายใน F11

### ข้อมูลรอบ QA

| รายการ | ค่า |
|---|---|
| ชื่อคู่มือ | คู่มือใช้งาน Full UAT สำหรับทีม (xPay / xPay) |
| เวอร์ชันที่ทดสอบ (candidate) | branch `r2-usable` @ `758cc0312a79a5b76ff17786666ba3bc20860e7e` |
| วันที่ของรอบที่บันทึกผล | 2026-12-09 (round2 — ผลรันจริงอยู่ใน §7) |
| ผู้รับผิดชอบ | ____________ (ผู้รันรอบ กรอกชื่อ/วันที่จริงตอนรันแต่ละครั้ง) |
| ที่เก็บผลรอบนี้ | `/Volumes/M2_1TB/xdev/xPay/.re/round2/` (logs/, evidence/, checkpoints/) |
| worktree ที่รัน | `/tmp/xpay-r2-candidate` (=`/private/tmp/xpay-r2-candidate`, inode เดียวกัน) |

**ระดับผลของคู่มือชุดนี้: Local demo/sandbox เท่านั้น** — SQLite + connector Simulator + test mode ของ xPay เท่านั้น **ไม่ใช่** provider sandbox จริง (ยังติด D01 / D-level decision) **ไม่ใช่** production และ **ไม่แตะระบบชำระเงินจริง** ทุกชุดในคู่มือนี้ใช้ simulator/synthetic เท่านั้น

**ข้อห้าม (มีผลทุกขั้นตอน):**

1. ห้าม push/merge เข้า `main` หรือ `origin` — รันงานบน worktree candidate เท่านั้น
2. ห้ามแตะ `pkg/hub/looseperms_test.go` และ submodule `paymux-thai` ใน main checkout (`/Volumes/M2_1TB/xdev/xPay`) — เป็นงานค้างของเจ้าของ
3. ห้ามใช้ production credentials / live keys (`pmx_live_*`) ใด ๆ
4. ห้ามแก้ไขแต่งตัวเลข หรือปั้นผลเทส — รายงานทุกอย่างตามคำสั่งจริง + exit code จริง
5. ห้ามรัน `make kill` / `make dev` / `make clean` ระหว่างรอบ (ดู §4.4)

---

### 1. วัตถุประสงค์และขอบเขต

#### 1.1 วัตถุประสงค์

- พิสูจน์ flow การชำระเงินครบวงจรของ hub บนสภาพแวดล้อม local ด้วยชุด UAT จริง 13 ชุด (§3)
- เก็บหลักฐาน (log / exit code / results.json / traces) ต่อชุดเพื่อป้อน gate G01–G21 ใน `docs/QA-PLAN.md`
- รายงาน gap ที่รู้อยู่แล้วอย่างตรงไปตรงมา (§10) เพื่อการตัดสินใจของเจ้าของ

#### 1.2 ขอบเขตของรอบนี้

- **อยู่ในขอบเขต:** SQLite (demo default), connector Simulator, test mode, ตัวอย่างใน `examples/` ทั้งสาม, hub dashboard, เว็บสาธารณะ (xpay-home), e2e บน SQLite + PostgreSQL ใน Docker (postgres:17, context orbstack)
- **ไม่อยู่ในขอบเขต:** ดู §1.3

#### 1.3 สิ่งที่ยังกั้น Full UAT จริง

| รายการ | สถานะ | อ้างอิง |
|---|---|---|
| D01 — AutoPeer manuals/sandbox/payment verification rules | owner decision ค้าง | `.planning/DECISIONS-REQUIRED.md:11` |
| D06 — jurisdiction/AML/KYC และหลักฐานเปิดใช้เงินจริง (real-money enablement) | owner decision ค้าง | `.planning/DECISIONS-REQUIRED.md:11` |
| D08 — k6 thresholds และ UAT capacity (perf acceptance) | owner decision ค้าง | `.planning/DECISIONS-REQUIRED.md:11`, `docs/QA-PLAN.md:64` |
| Phase 04–05 ของ platform (`xpay-platform/`) — financial core / payment integration ฝั่ง Rust | ยังไม่ถึง phase (platform E2E-001–030 อยู่ Phase 10–11) | `xpay-platform/.planning/ROADMAP.md` |
| submodule `paymux-thai` pin `4d1843e` ต้อง publish/เข้าถึงได้ทั้งทีม | pin ตรวจผ่านในรอบนี้ แต่ยังไม่ได้ publish | ผลตรวจ §2.2 |
| promptpay-checkout ในชุด UAT | BLOCKED — ต้อง test origin/key ของ xPay Thai | `checkpoints/WT7.md:45`, `evidence/WT7.md:137` |

---

### 2. สภาพแวดล้อมและ prereq

#### 2.0 ที่ทำงานทั้งหมด

- worktree candidate: `/tmp/xpay-r2-candidate` branch `r2-usable` @ `758cc031` — **รันชุด UAT ทั้งหมดที่นี่เท่านั้น**
- worktrees อื่นของ repo (ห้ามสับสน): `/tmp/xpay-r2-e2e` @ `fd4e2759` (branch `integration/wt5-e2e`), `/tmp/xpay-r2-fix` @ `8c0a073a` (branch `fix/g05-test-isolation`) — ตรวจด้วย `git worktree list`
- ผล/หลักฐานรอบนี้อยู่ที่ main checkout: `/Volumes/M2_1TB/xdev/xPay/.re/round2/`

#### 2.1 เวอร์ชันเครื่องมือ (ตรวจจริงแล้วในรอบเขียนคู่มือ)

| เครื่องมือ | เวอร์ชัน | คำสั่งตรวจ |
|---|---|---|
| go | go1.27.4 darwin/arm64 | `go version` |
| bun | 1.4.3 | `bun --version` |
| python3 | 3.13.9 | `python3 --version` |
| node | v24.23.0 | `node --version` |
| sqlite3 | 3.51.0 | `sqlite3 --version` |
| docker | 29.4.0 | `docker --version` |
| psql | **ไม่มีในเครื่อง** | `psql --version` → `command not found` |
| playwright-core (frontend) | 1.64.1 → ต้องการ chromium-headless-shell rev **1248** | อ่าน `frontend/node_modules/playwright-core/{package.json,browsers.json}` |
| chromium headless shell | มีในแคช `~/Library/Caches/ms-playwright/chromium_headless_shell-1248` | `ls ~/Library/Caches/ms-playwright` |

ข้อจำกัด: **ไม่มี psql** → ทาง PostgreSQL ทุกจุดต้องผ่าน `scripts/e2e-psql.sh` (docker exec) หรือ `make test-pg` (Makefile:92-98 ใช้ psql ของ container เอง)

#### 2.2 ตรวจ submodule pin (2 คำสั่ง — ต้องทำก่อนชุดแรก)

```bash
cd /tmp/xpay-r2-candidate
git rev-parse HEAD:paymux-thai
git -C paymux-thai rev-parse HEAD
```

ต้องได้ `4d1843e2543356f2419fcb71065a3a1865f00701` **ทั้งสองฝั่ง** (ตรวจจริงแล้วตรงกันทั้งคู่) — `scripts/e2e-full.sh:8-13` จะ `exit 1` ทันทีถ้าไม่ตรง

#### 2.3 เลือก Docker context — orbstack เท่านั้น

```bash
docker context show                          # ต้องเป็น orbstack
docker --context orbstack images | grep postgres   # ต้องมี postgres:17
```

- ตรวจแล้ว: context ปัจจุบัน = `orbstack`, image `postgres:17` มีแล้ว
- **ห้ามใช้** context `remote` (tcp://10.252.1.37:2375) และ `xerp2052` (10.252.1.2) — ชี้ไปเครื่อง/ระบบอื่น
- `scripts/e2e-full.sh:17` ตั้ง `E2E_DOCKER_CONTEXT=orbstack` เป็นค่าเริ่มต้นอยู่แล้ว

#### 2.4 บิล `bin/xpay` ใหม่ให้ตรง HEAD

```bash
cd /tmp/xpay-r2-candidate && go build -o bin/xpay ./cmd/xpay
./bin/xpay version
```

- เหตุผล: `examples/payment-tester/uat/run.sh:14-17` **จะไม่ build ใหม่** ถ้า `bin/xpay` มีอยู่แล้ว — ไบนารีเก่าจะถูกใช้เงียบ ๆ (รอบนี้พบ bin เก่า `sdk/go/v0.3.0-204-gf332e552` ก่อน build; หลัง build = `xpay sdk/go/v0.3.0-205-g758cc031-dirty` — คำว่า `dirty` มาจาก artifact `uat/results.json` ที่ suite เองแก้)
- `scripts/smoke.sh:15-19` build `bin/xpay` + `bin/smoke` เองทุกรอบ

#### 2.5 ติดตั้ง chromium-headless-shell

```bash
bun install --cwd frontend --frozen-lockfile
cd frontend && bun x playwright install chromium-headless-shell
```

- ตรวจแล้ว: bun.lock ตรง (`Checked 291 installs … no changes`), แคช rev 1248 มีแล้ว (ไม่ต้องโหลดใหม่ถ้าแคชอยู่)
- หมายเหตุ: `paymux-thai/frontend/node_modules` ยังไม่มี — ให้ `e2e-full.sh:97-98` ติดตั้งเอง

#### 2.6 ล้าง env ค้าง + ตรวจว่าไม่มี .env/data ใน candidate

```bash
env | grep -E '^(XPAY_|HOME_TEST_PORT|E2E_|DOCKER_HOST)'   # ต้องว่าง
ls .env data 2>&1                                            # ต้อง not found ทั้งคู่ (ตรวจแล้ว: ไม่มี)
```

- `frontend/dashboard/e2e/hub-env.ts:15-17` strip `XPAY_*` ออกจาก shell/.env อยู่แล้ว แต่ env ที่ export ค้าง (เช่น `HOME_TEST_PORT`, `XPAY_E2E_PORT`) ยังส่งผล → **unset ก่อนรันทุกชุด**

#### 2.7 ตรวจพอร์ตก่อนชุด manual

พอร์ตที่ต้องว่าง: `8080`/`9100` (hub), `9090` (payment-tester), `8060`/`8061` (ตัวอย่าง), `8051` (make dev), `8092` (pw-home), `8093`/`8193` (pw-dashboard), `8094`/`8194` (pw-wt5)

```bash
lsof -nP -iTCP:8080 -sTCP:LISTEN   # ตัวอย่าง — ทำซ้ำกับพอร์ตแต่ละตัว
```

- บทเรียนรอบนี้: `127.0.0.1:8080` ถูก process ที่ไม่เกี่ยว (`xerp-serv` pid 1494) ยึดอยู่ → ชุด pt-manual-ui ต้องย้าย hub ไป `18080`/`19100` (ดู §5 F12)

#### 2.8 บัญชี/keys ที่ระบบสร้างให้ (ไม่มีใครต้องเตรียมเอง)

UAT ทุกชุด **first-run setup สร้างเอง** — ไม่มีบัญชีจริง ไม่มี key จาก provider จริง:

| สิ่งที่ระบบสร้าง | ตัวอย่างค่าจากรันจริง | สร้างที่ไหน |
|---|---|---|
| Test API key (`pmx_test_sk_…`) | ออกหลัง setup สำเร็จ (`pmx_test_sk_[redacted]` ใน results.json) | first-run setup ของ hub — UAT-00, pt-manual-ui |
| Admin user (e2e Playwright) | `owner@example.com` / `correct horse battery` (development mode, 2FA skip) | `frontend/dashboard/e2e/global-setup.ts:8-9` |
| App (merchant) | `app_01m9c4yk7zefk8vwyy6535xk7t` (wt7), `app_01m9c58p0qf2q84zye07v8kn18` (pw-dashboard seed), slug `Demo` | UAT-00 / `global-setup.ts:56` |
| Simulator provider account | `pa_01m9c4yk84efk9j1hz24xv3qsw` (wt7) | UAT-00 |
| Webhook endpoint + signing secret | `whsec_…` + receiver `http://127.0.0.1:53302/hooks` (port สุ่ม) | UAT-00 |
| FX rate seed | USD `83.2500` | `global-setup.ts` fx set block |
| Admin/app seed เพิ่มของ Playwright | `usr_01m9c58p05fdhv03djk13ykr2t` (dashboard), `usr_01m9c5bb5sepatn5jrzn319r5j` (wt5) | globalSetup + `cmd/xpay-e2eseed` |
| `setup_code` ของ first-run | redacted ใน log e2e-full (`"setup_code":"[redacted]"`) | `e2e-full.sh:41` |

ทุก key ข้างบนเป็นค่าของ instance ชั่วคราวที่ถูกลบพร้อม data dir — ห้ามนำออกไปใช้ที่อื่น และ redaction บังคับใช้กับ log สาธารณะ (§8.1)

---

### 3. ตารางลำดับรัน Full UAT (13 ชุด)

รันตามลำดับ phase A → G **ทีละชุด** เว้นแต่ระบุว่ารันคู่กันได้:

| # | id | phase | คำสั่ง (ย่อ — เต็มใน §5) | เจ้าของพอร์ต | จัดการ backend เอง? | รันคู่กันได้? |
|---|---|---|---|---|---|---|
| 1 | wt7-uat | A | `go build … && bash uat/run.sh` | สุ่ม (`net.Listen 127.0.0.1:0`) | ใช่ — driver boot hub เอง (`uat/main.go:9-13`) | รันเดี่ยว |
| 2 | examples-tests | A | `go test ./examples/...` + unittest + node --test | ไม่มี | ไม่มี backend | รันคู่กับชุดไม่มีพอร์ตได้ (รอบนี้รันทีละตัว) |
| 3 | smoke-sqlite | A | `env -u XPAY_TEST_POSTGRES_URL XPAY_SMOKE_SQLITE_ONLY=1 bash scripts/smoke.sh` | สุ่ม (`bin/smoke -free-port` — smoke.sh:19,44-45) | ใช่ — build bin เอง (smoke.sh:15-19) | ห้ามคู่กับชุดที่ build `bin/xpay` พร้อมกัน |
| 4 | pw-home | B | `HOME_TEST_PORT=8092 bun run --cwd frontend test:home` | 8092 | ใช่ — webServer build home เอง (`playwright.home.config.ts:18-19`) | **ห้ามคู่**กับชุดที่เขียน `cmd/xpay-home/dist` (§4.3) |
| 5 | pw-dashboard | B | `XPAY_E2E_PORT=8093 bun run --cwd frontend test:dashboard` | 8093 (+8193) | ใช่ — globalSetup build+seed+serve เอง | **ห้ามคู่**กับชุด browser อื่น |
| 6 | pw-wt5 | B | `XPAY_E2E_PORT=8094 bun x playwright test --config playwright.wt5.config.ts` | 8094 (+8194) | ใช่ — globalSetup เดียวกัน | ห้ามซ้อนกับ pw-dashboard (env `XPAY_E2E_PORT` ตัวเดียวกัน) |
| 7 | smoke-pg | C | docker run postgres:17 + `XPAY_SMOKE_POSTGRES_ONLY=1 bash scripts/smoke.sh` | host port สุ่มของ container | ใช่ — PG container ของตัวเอง | รันเดี่ยวหลัง phase B เสร็จ |
| 8 | e2e-full | D | `E2E_DOCKER_CONTEXT=orbstack bash scripts/e2e-full.sh` | สุ่มทั้งหมด (e2e-full.sh:50-70) + PG container เอง (trap :25-31) | ใช่ — จัดการทุกอย่างเอง | **รันเดี่ยว ชุดเดียวตลอดเวลา** |
| 9 | ci-checks | E | `bash scripts/ci.sh checks` | ไม่มี (build อย่างเดียว) | ไม่มี | **ห้ามคู่**กับ browser (เขียน `web/static/dashboard` + `cmd/xpay-home/dist`) |
| 10 | go-regression | E | `make test` แล้ว `make test-all` | ไม่มี (test-pg เป็น container ชั่วคราวเอง) | ใช่ (PG ephemeral — Makefile:92-93) | รันหลัง browser ทั้งหมด (CPU หนัก, timeout 30m) |
| 11 | dw-sandbox-ui | F | `go run ./examples/deposit-withdraw-sandbox` + manual HTTP checks | 8060 | แอป in-memory standalone | รันทีละตัว หลังชุดอัตโนมัติ |
| 12 | pt-manual-ui | F | hub (18080/19100) + payment-tester (:9090) manual flow | 18080/19100/9090 (แผนเดิม 8080/9100 — ถูกยึด) | ต้อง setup เอง | รันทีละตัว หลังชุดอัตโนมัติ |
| 13 | pp-checkout | G | **BLOCKED** — ต้อง origin/key ของ xPay Thai | 18081/19101 (แผน) | ต้อง hub xPay Thai | ไม่ถูกรัน (ดู §9) |

เหตุผลลำดับ: A (ไม่มีพอร์ตคงที่/ของร่วม) → B (พอร์ตคงที่ + build output ร่วม → ทีละตัว) → C (PG ของตัวเอง) → D (ชุดใหญ่จัดการเองทั้งหมด → เดี่ยว) → E (build output ร่วม + CPU หนัก → หลัง browser) → F (manual เปิดค้าง → หลังหมด) → G (blocked)

---

### 4. ตารางพอร์ตและทรัพยากร

#### 4.1 พอร์ตคงที่

| พอร์ต | เจ้าของ | ชุด |
|---|---|---|
| 8080 / 9100 | hub (แผนเดิม pt-manual-ui) — **รอบนี้ใช้ 18080/19100 แทน** เพราะ 8080 ถูก xerp-serv ยึด | pt-manual-ui |
| 9090 | payment-tester (`examples/payment-tester/internal/config/config.go:23,26`) | pt-manual-ui |
| 8060 (default; เปลี่ยนด้วย `-port 8061`) | deposit-withdraw-sandbox (`examples/deposit-withdraw-sandbox/main.go:150`) | dw-sandbox-ui |
| 8051 | `make dev` website (`Makefile:37`) | ห้ามใช้ระหว่างรอบ |
| 8092 | playwright home (`frontend/playwright.home.config.ts:5`) | pw-home |
| 8093 + 8193 | playwright dashboard (`frontend/playwright.dashboard.config.ts:6`); internal = port+100 ตาม `frontend/dashboard/e2e/hub-env.ts:23` | pw-dashboard |
| 8094 + 8194 | playwright wt5 (`frontend/playwright.wt5.config.ts:7` + hub-env.ts:23) | pw-wt5 |

#### 4.2 พอร์ตสุ่ม (ไม่ชนกันเองตาม design)

- **wt7-uat**: hub/tester/sandbox/receiver ทุกตัวผ่าน `net.Listen 127.0.0.1:0` — ผลรัน run2 ใช้ `53298` (hub), `53302` (webhook receiver), `53303`, `53312`, `53326` (ตรวจจาก log)
- **smoke**: `bin/smoke -free-port` (`scripts/smoke.sh:19,44-45`)
- **e2e-full**: `browser_ports()` (`e2e-full.sh:50-70`) + PG host port สุ่มของ Docker

#### 4.3 ทรัพยากรร่วมที่ห้ามชน

1. **Build output เดียวกัน**: `web/static/dashboard` (`frontend/dashboard/vite.config.ts:60`) และ `cmd/xpay-home/dist` (`frontend/home/vite.config.ts:35`) — ชุดที่เขียนทั้งคู่: pw-home, pw-dashboard, pw-wt5, e2e-full, ci-checks → **ห้ามรันซ้อนกัน**
2. **env `XPAY_E2E_PORT` ตัวเดียวกัน**: `playwright.dashboard.config.ts:6` ↔ `playwright.wt5.config.ts:7` → pw-dashboard กับ pw-wt5 ห้ามซ้อน
3. **PG container**: แต่ละชุดมีของตัวเอง (smoke-pg, e2e-full, make test-pg) — ไม่แชร์ DB กัน; ทุกชุด SQLite เป็น throwaway ใน tmp
4. **`bin/xpay`**: ห้าม build ซ้อนระหว่างชุด (smoke, wt7-uat, ci-checks ต่าง build เอง)

#### 4.4 คำเตือนเด็ดขาดระหว่างรัน

- **ห้าม `make kill`** — `Makefile:130-137` pkill xpay/xpay-home ทุกตัวของ user นั้นทิ้ง (รวม hub ของชุดที่กำลังรัน)
- **ห้าม `make dev`** — `Makefile:37-45` เปิด 8051 + hub ค้าง
- **ห้าม `make clean`** — `Makefile:15-18` ลบ `frontend/node_modules` + `web/static/dashboard` + `bin/` กลางรัน

---

### 5. คำสั่งรันจริงรายชุด

ทุกคำสั่งใน section นี้**คัดจากผลรันจริงของรอบ 2026-12-09** (log ที่ §7) — ห้ามดัดแปลงโดยยังไม่ทดสอบเอง ก่อนรันทุกชุด: `unset` env ตาม §2.6 และรันจาก `/tmp/xpay-r2-candidate`

#### A1 — wt7-uat (สถานการณ์ UAT-00..08)

**prereq:** bin/xpay ตรง HEAD (§2.4)

```bash
cd /private/tmp/xpay-r2-candidate && go build -o bin/xpay ./cmd/xpay && cd examples/payment-tester && bash uat/run.sh; echo "exit=$?"; cat uat/results.json
```

- **เกณฑ์ผ่าน:** `exit=0` และ `results.json` ของรอบนี้มี `"pass": 9, "fail": 0` สำหรับ UAT-00..08 ข้อความสรุปจาก runner คือ `results written to uat/results.json (9 pass, 0 fail)`
- **ผลจริง:** exit=0 — run2 ผ่านทั้ง 9 (`2026-12-09T00:58:41Z` → `00:59:53Z`)
- **log:** `/Volumes/M2_1TB/xdev/xPay/.re/round2/logs/uat-wt7-uat.log` (มี 2 runs: run1 `EXIT=1` บรรทัด 433, run2 `EXIT=0` บรรทัด 930)
- **ผลผลิต:** `examples/payment-tester/uat/results.json`
- **หมายเหตุ run1 (บทเรียน):** รันด้วย path `/tmp/xpay-r2-candidate` แล้วล้มที่ UAT-01 — `uat/main.go:745-746` spawn `go run /tmp/.../deposit-withdraw-sandbox` แต่ env `PWD=examples/payment-tester` (จาก `run.sh:11`) ทำให้ Go resolve module root เป็น `/private/tmp/...` แล้วปฏิเสธ path `/tmp/...` (`directory … outside main module`) → ใช้ path จริง `/private/tmp/xpay-r2-candidate` (inode เดียวกัน) จะผ่าน — รันซ้ำด้วยแผนเดิมทุกประการ

#### A2 — examples-tests (4 คำสั่งย่อย)

```bash
cd /tmp/xpay-r2-candidate && go test ./examples/...; echo "exit=$?"; (cd examples/payment-tester && go test ./...; echo "exit=$?"); python3 -m unittest discover -s examples/webhook-receiver -p 'test_*.py'; echo "exit=$?"; node --test examples/webhook-receiver-js/receiver.test.mjs; echo "exit=$?"
```

- **เกณฑ์ผ่าน:** ทั้ง 4 exit=0 (`SUBEXITS cmd1=0 cmd2=0 cmd3=0 cmd4=0`)
- **ผลจริง:** exit=0 — cmd1 `ok` 5 packages, cmd2 `ok` internal/controller + dotenv, cmd3 `Ran 4 tests … OK`, cmd4 `pass 4 fail 0`
- **log:** `.re/round2/logs/uat-examples-tests.log`

#### A3 — smoke-sqlite

```bash
cd /tmp/xpay-r2-candidate && env -u XPAY_TEST_POSTGRES_URL XPAY_SMOKE_SQLITE_ONLY=1 bash scripts/smoke.sh; echo "exit=$?"
```

- **เกณฑ์ผ่าน:** จบด้วย `SMOKE OK` + `smoke: all runs passed`, exit=0
- **ผลจริง:** exit=0 — script build bin เอง (smoke.sh:15-19) แล้วผ่านทุก step: first-run setup, test app, GST profile, simulator provider, webhook endpoint, API payment create, cross-app key isolation (403), pay page → simulator, Succeed → /return → shop, signed `payment.succeeded`, invoice PDF, partial refund, provider-dashboard refund, pending → success by webhook, failed payment
- **log:** `.re/round2/logs/uat-smoke-sqlite.log`

#### B4 — pw-home

```bash
cd /tmp/xpay-r2-candidate && bun install --cwd frontend --frozen-lockfile && (cd frontend && bun x playwright install chromium-headless-shell) && HOME_TEST_PORT=8092 bun run --cwd frontend test:home; echo "exit=$?"
```

- **เกณฑ์ผ่าน:** `6 passed`, exit=0
- **ผลจริง:** 6 passed (12.3s) exit=0 — docs plain-text, search/internal-links/copying/mobile-guide, guide anchors ทั้งสอง theme, payment outcomes แยก accounting vs delivery, themes desktop+mobile + persist, system-dark + keyboard tabs
- **log:** `.re/round2/logs/uat-pw-home.log`

#### B5 — pw-dashboard

```bash
cd /tmp/xpay-r2-candidate && bun install --cwd frontend --frozen-lockfile && (cd frontend && bun x playwright install chromium-headless-shell) && XPAY_E2E_PORT=8093 bun run --cwd frontend test:dashboard; echo "exit=$?"
```

- **เกณฑ์ผ่าน:** `39 passed`, exit=0
- **ผลจริง:** 39 passed (42.0s) exit=0 — default-currency 3, idle 1, oauth-consent 3, payment-timeline 5, peek 4, phone 4, reauth 1, risk-review 2, tabs 5, themes 2, workspace 9
- **สิ่งที่ globalSetup ทำ (`frontend/dashboard/e2e/global-setup.ts`):** build dashboard → `web/static/dashboard` (:27-28), temp data `xpay-e2e-*` (:19), build xpay + e2eseed (:30-31), migrate + seed admin/app/FX (:42-66), spawn serve บน 8093 + internal 8193 (`hub-env.ts:23`)
- **log:** `.re/round2/logs/uat-pw-dashboard.log`

#### B6 — pw-wt5

```bash
cd /tmp/xpay-r2-candidate && bun install --cwd frontend --frozen-lockfile && (cd frontend && XPAY_E2E_PORT=8094 bun x playwright test --config playwright.wt5.config.ts); echo "exit=$?"
```

- **เกณฑ์ผ่าน:** exit=0 + ทุก test ผ่าน
- **ผลจริง:** 5 passed (10.8s) exit=0
- **ขอบเขต (สำคัญ):** candidate มีแค่ `wt5-mobile360.e2e.ts` + `wt5-permissions.e2e.ts` (5 tests: sign-in keyboard 360px, shortcut sheet, key pages fit 360px, viewer vs admin permissions, anonymous approve → sign-in) — **`wt5-e2e-flow.e2e.ts` (13 tests) อยู่ใน worktree อื่น `/tmp/xpay-r2-e2e` @ `fd4e2759` และไม่ได้รันจากที่นี่**
- **log:** `.re/round2/logs/uat-pw-wt5.log`

#### C7 — smoke-pg

```bash
cd /tmp/xpay-r2-candidate && cid=$(docker --context orbstack run -d --rm --tmpfs /var/lib/postgresql/data:rw,size=768m -p 127.0.0.1::5432 -e POSTGRES_PASSWORD=e2e-local-only -e POSTGRES_DB=xpay_test postgres:17) && export E2E_PG_CONTAINER=$cid E2E_DOCKER_CONTEXT=orbstack && (for i in $(seq 1 30); do docker --context orbstack exec "$cid" psql -U postgres -d xpay_test -v ON_ERROR_STOP=1 -Atc 'select 1' >/dev/null 2>&1 && break; sleep 1; done) && port=$(docker --context orbstack port "$cid" 5432/tcp); port=${port##*:}; export XPAY_SMOKE_PSQL="$PWD/scripts/e2e-psql.sh" XPAY_TEST_POSTGRES_URL="postgres://postgres:e2e-local-only@127.0.0.1:${port}/xpay_test?sslmode=disable"; XPAY_SMOKE_POSTGRES_ONLY=1 bash scripts/smoke.sh; rc=$?; docker --context orbstack stop "$cid" >/dev/null 2>&1 || true; echo "exit=$rc"; exit $rc
```

- **เกณฑ์ผ่าน:** header `################ smoke test: postgres ################` + `smoke: all runs passed`, exit=0
- **ผลจริง:** exit=0 — ทุก step เหมือน A3 บน PG (15 steps)
- **log:** `.re/round2/logs/uat-smoke-pg.log`
- **หมายเหตุ:** ไม่มี psql ในเครื่อง → ใช้ `scripts/e2e-psql.sh` (`XPAY_SMOKE_PSQL`) + `docker exec`

#### D8 — e2e-full (ชุดใหญ่ — รันเดี่ยว)

```bash
cd /tmp/xpay-r2-candidate && E2E_DOCKER_CONTEXT=orbstack bash scripts/e2e-full.sh; echo "exit=$?"
```

- **prereq:** submodule pin ตรง (§2.2 — script ตรวจเอง `e2e-full.sh:8-13`), context orbstack, image postgres:17
- **หมายเหตุ:** `scripts/e2e-full.sh` ไม่มี executable bit → เรียกด้วย `bash` เสมอ
- **เกณฑ์ผ่าน:** ทุกแถวใน summary.tsv มี `exit=0` (18 แถว), final exit=0
- **ผลจริง:** 18/18 exit=0 — xpay 8 stages (browser-dependencies, chromium, sqlite public-web/dashboard/simulator-smoke, postgres provision/ready/simulator-smoke) + thai 10 stages (+ sqlite/postgres promptpay)
- **log:** `.re/round2/logs/uat-e2e-full.log` + dir ผลลัพธ์จาก mktemp (`e2e-full.sh:18-22`) ประกอบด้วย `summary.tsv`, `revisions.txt`, per-stage `*.log`, Playwright traces (`*-traces/`), JSON output (`*-public.json`, `*-dashboard.json`) — รอบนี้อยู่ที่ `/var/folders/…/T/xpay-e2e-full.DQ4qWq/` (เก็บไว้เป็นหลักฐาน; trap ลบเฉพาะ PG container — `e2e-full.sh:25-31`)
- **redaction:** ทุก per-stage log ถูก sed ก่อนเขียน (`e2e-full.sh:41`)

#### E9 — ci-checks

```bash
cd /tmp/xpay-r2-candidate && bash scripts/ci.sh checks; echo "exit=$?"
```

- **เกณฑ์ผ่าน:** จบด้วย `==> ci.sh checks: OK`, exit=0
- **ผลจริง:** exit=0 (286 บรรทัด) — ผ่านทุก stage: no-attribution, gofmt, typecheck+build (dashboard 2215 modules, home 2423 modules), vitest 44 files/438 tests, signed webhook receivers (Python+Node), go vet, Go SDK, JS SDK, API snapshot, capability matrix, shard map, staticcheck v0.8.2 (no findings), govulncheck v1.9.0 (0 vulnerabilities)
- **log:** `.re/round2/logs/uat-ci-checks.log`
- **ข้อควรระวัง:** staticcheck/govulncheck รันผ่าน `go run …@version` (`ci.sh:125-135`) — ต้องมี module cache/เครือข่าย

#### E10 — go-regression

```bash
cd /tmp/xpay-r2-candidate && make test; echo "sqlite_exit=$?"; make test-all; echo "all_exit=$?"
```

- **เกณฑ์ผ่าน:** `sqlite_exit=0` และ `all_exit=0`
- **ผลจริง:** SUBEXITS sqlite=0 all=0 — `make test` = `go test -race -timeout 30m ./...` (`Makefile:57-58`), `make test-all` = test + test-pg (`Makefile:115`); ไม่มี `FAIL`/`panic`/`DATA RACE` ใน log (89 `ok` แถวต่อ phase)
- **PG phase:** `XPAY_TEST_POSTGRES_URL` ว่าง → test-pg start container ephemeral เอง + trap ลบ (`Makefile:92-93`) แล้ว `XPAY_REQUIRE_PG=1 go test -race` (`Makefile:113`)
- **log:** `.re/round2/logs/uat-go-regression.log`
- **รันหลังชุดอื่นเสร็จ** (CPU หนัก, timeout 30m)

#### F11 — dw-sandbox-ui (manual)

```bash
# 1) paired tests
cd /tmp/xpay-r2-candidate && go test ./examples/deposit-withdraw-sandbox -count=1 -v -run 'TestDepositWithdrawFlow|TestConcurrentDeposits' && go test ./examples/deposit-withdraw-sandbox -count=1
# 2) เปิดแอป (ค้างไว้ระหว่าง manual checks)
go run ./examples/deposit-withdraw-sandbox        # → http://127.0.0.1:8060 (main.go:150; เปลี่ยนด้วย -port 8061)
```

- **เกณฑ์ผ่าน:** tests PASS + manual HTTP checks ทุกข้อ `[ok]` + `checks_failed=0`, exit=0
- **ผลจริง (run2):** 14 `[ok]` / 0 `[FAIL]` exit=0 — GET / 200; deposit 100 → 303 + balance 100.00; withdraw 250 เกิน → 303 + `ยอดเงินไม่เพียงพอ` + balance คงเดิม; withdraw 50 → 303 + balance 50.00; amount `abc` → 422; token ซ้ำ → 303 reuse รายการเดิม (idempotency ที่ `main.go:49-52`)
- **log:** `.re/round2/logs/uat-dw-sandbox-ui.log` (run1 `EXIT=1` บรรทัด 30 = harness bug ของผู้รันที่ใช้ token ซ้ำทุก POST จนโดน no-op — บันทึกไว้ตรง ๆ; run2 `EXIT=0` บรรทัด 62)
- **cleanup:** ปิด server + เช็คพอร์ต 8060 ว่างก่อนจบชุด

#### F12 — pt-manual-ui (manual, มี DEVIATION)

**DEVIATION จากแผน:** แผนกำหนด hub 8080/9100 แต่ `127.0.0.1:8080` ถูก `xerp-serv` (pid 1494, process ที่ไม่เกี่ยว — ไม่ถูก kill) ยึด → ใช้ hub **18080/19100** แทน; payment-tester คง :9090 คำสั่งแผนแบบ 8080 ตรง ๆ **ไม่ได้รัน** เพราะ prereq (พอร์ตว่าง) ไม่ผ่าน

```bash
# 1) hub พร้อม first-run setup ผ่าน HTTP (setup_code จาก hub log → POST /setup → ได้ pmx_test_sk_ key)
cd /tmp/xpay-r2-candidate && XPAY_ENV=development XPAY_BASE_URL=http://localhost:18080 XPAY_LISTEN=127.0.0.1:18080 XPAY_INTERNAL_LISTEN=127.0.0.1:19100 XPAY_DATA_DIR=/tmp/uat-pt-data XPAY_MASTER_KEY=$(head -c32 /dev/urandom | base64) XPAY_DEV_SKIP_2FA=true XPAY_ALLOW_PRIVATE_WEBHOOKS=true ./bin/xpay &
# 2) payment-tester ชี้ไป hub แล้วรัน
cd examples/payment-tester && cp .env.example .env   # แก้ XPAY_URL=http://localhost:18080 + XPAY_API_KEY
go run .
# 3) manual flow: POST /pay → hub checkout → /sim/ → Succeed → /return/ → status=succeeded
#    + ตรวจ GET /api/payments/{id} + GET /payments + hub GET /v1/payments
```

- **เกณฑ์ผ่าน:** `checks_failed=0`, exit=0 + ทุกข้อ `[ok]`
- **ผลจริง (run2):** exit=0, checks_failed=0 — **แต่จำนวน pass ยืนยันไม่ได้:** รายงาน 18 แต่ grep log ฝั่ง run2 นับได้ **19 `[ok]`** (0 `[FAIL]`) → ดู §7 หมายเหตุ
- **log:** `.re/round2/logs/uat-pt-manual-ui.log` (run1 `EXIT=1` บรรทัด 48 = harness bugs 2 ข้อของผู้รัน; run2 `EXIT=0` บรรทัด 96)
- **bin:** `./bin/xpay` เวอร์ชัน `sdk/go/v0.3.0-205-g758cc031-dirty` (dirty = artifact results.json)
- **cleanup:** ปิด hub+tester, ลบ `.env`, ลบ `/tmp/uat-pt-data`, เช็คพอร์ตว่าง

#### G13 — pp-checkout (รอบเดิม BLOCKED)

ดู §9 — ต้อง test origin/key ของ xPay Thai (`checkpoints/WT7.md:45`); guard ที่ `examples/promptpay-checkout/main.go:191,196` บังคับ `XPAY_API_ORIGIN`/`XPAY_CHECKOUT_ORIGIN`/`XPAY_TEST_KEY_FILE` → exit 1 ทั้งสอง attempt (log `.re/round2/logs/uat-pp-checkout.log` `EXIT=1` บรรทัด 16 และ 52)

วิธีเตรียมรอบใหม่: ใช้ xPay Thai Hub สำหรับ Test, ตั้ง Hosted Checkout และ provider PromptPay สำหรับ THB บน app เดียวกับ test secret key ที่มีสิทธิ์ `payments:write` ใช้ข้อมูลผู้รับจำลอง ตั้ง API origin เป็น URL ที่โปรแกรมเข้าถึงได้ และ checkout origin เป็น URL ที่ Hub ใช้ออกลิงก์ชำระ หากรันบนเครื่องเดียวกัน ให้ใช้ loopback origin เดียวกันทั้งคู่ เก็บ key หนึ่งบรรทัดไว้ในไฟล์สิทธิ์ 0600 นอก repo แล้วตั้งพาธผ่าน `XPAY_TEST_KEY_FILE`

โน้ตบุ๊ก QA รุ่นล่าสุดมีเซลล์ 13A–13C สำหรับตั้งค่า ตรวจไฟล์ และรันจริง ผลของรอบเดิมใน §7 ยังเป็นหลักฐานของรอบนั้น

---

### 6. เกณฑ์ผ่านรายชุด (acceptance criteria) และผูกกับ gates

#### 6.1 เกณฑ์รวมต่อชุด

| ชุด | เกณฑ์ผ่าน | gate/invariant ที่ผูก |
|---|---|---|
| wt7-uat | 9/9 PASS + exit 0 + results.json `pass=9 fail=0` (UAT-00..08) | ราย scenario ดูตาราง 6.2 |
| pw-home / pw-dashboard / pw-wt5 | exit 0 + ทุก test ผ่าน + traces มี | **G19** Browser E2E (`docs/QA-PLAN.md:54`); wt5 permissions → **G09** AuthN/AuthZ ส่วน RBAC (`docs/QA-PLAN.md:44`) |
| smoke-sqlite / smoke-pg | `smoke: all runs passed` + exit 0 | **G12** (payment flows), **G18** signed webhook (`docs/QA-PLAN.md:53`), invariants ตาม flow ที่ smoke ขับ |
| e2e-full | summary.tsv ทุกแถว exit=0 (18 แถว) + final exit 0 | **G19** (browser stages) + **G10/G11/G17/G18** (idempotency/recon/webhook ผ่าน smoke + thai promptpay stages) |
| ci-checks | `==> ci.sh checks: OK` + exit 0 | **G20** Regression ส่วน static/contract (`docs/QA-PLAN.md:55`) |
| go-regression | sqlite_exit=0 + all_exit=0 | **G20** Regression เต็ม SQLite+PG (`docs/QA-PLAN.md:55`) |
| dw-sandbox-ui | tests PASS + checks_failed=0 | invariants amount/idempotency (ดู 6.2 UAT-02/03/04) |
| pt-manual-ui | checks_failed=0 + exit 0 | **G12** state machine + **G10** idempotency (manual observation) |
| pp-checkout | — (BLOCKED) | **G11/G18** ส่วน PromptPay ยังไม่มีจากชุดนี้ (มีจาก e2e-full thai promptpay stages แทน) |
| ทั้งหมด | ตาราง G01–G21 verdict ครบ + เหตุผลทุก non-PASS | **G21** Final Verification (`docs/QA-PLAN.md:56`) |

#### 6.2 ผูก scenario → gate/invariant (จาก `examples/payment-tester/uat/SCENARIOS.md`)

| Scenario | Gate / Invariant (ข้อความจากไฟล์) | บรรทัด |
|---|---|---|
| UAT-00 bootstrap | (ตั้งค่า: app, simulator, webhook, retry settings) | SCENARIOS.md:15-28 |
| UAT-01 success | G12 (state machine), invariant 5/6 (`docs/PAYMENT-INVARIANTS.md`) | SCENARIOS.md:39 |
| UAT-02 ยอดไม่พอ | invariant 6 (amount validation), G04 | SCENARIOS.md:50 |
| UAT-03 ยอดผิด | invariant 6, G04 | SCENARIOS.md:61 |
| UAT-04 duplicate/replay | G10 (idempotency), G11 (duplicate/replay), invariants 1–4 | SCENARIOS.md:72 |
| UAT-05 timeout | invariant 1 (ส่วน "ไม่สร้างซ้ำ"), G10 | SCENARIOS.md:83 |
| UAT-06 retry | G18 (webhook delivery & retry), G10, invariants 3/8 | SCENARIOS.md:94 |
| UAT-07 restart | invariant 11 ส่วน persistence; เกณฑ์ handoff WT7 "ประวัติยังอยู่หลัง restart" | SCENARIOS.md:106 |
| UAT-08 recon mismatch | G17 (reconciliation), invariant 11 | SCENARIOS.md:117 |

#### 6.3 ตาราง verdict G01–G21 รอบนี้

ยังไม่สรุปในเอกสารนี้ — การปิดรอบ UAT ต้องออกรายการ verdict ครบ G01–G21 (ทุกค่าที่ไม่ใช่ PASS ต้องมีเหตุผล) อ้างอิง §12.3 หลักฐานราย gate ที่มีแล้วของรอบนี้: G19/G20 จากชุด B/D/E (§7), G09/G10/G11/G12/G17/G18 จาก wt7 + smoke (§6.2), G04 จาก UAT-02/03

---

### 7. ตารางผลรันรอบนี้ (2026-12-09, candidate @ 758cc031)

**สถานะตรวจซ้ำ:** "verified" = ตรวจซ้ำด้วย grep/awk/cat บน log จริงแล้วตรงกับที่รายงาน; "unconfirmed" = ตัวเลขในรายงานไม่ตรงกับ log → **รายงานตามที่พบ ไม่แต่งเลข**

| # | ชุด | exit (รายงาน) | passed/failed (รายงาน) | สถานะตรวจซ้ำ | log (main checkout `.re/round2/logs/`) |
|---|---|---|---|---|---|
| 1 | wt7-uat | 0 | 9/0 | **verified** — `EXIT=` 2 บรรทัด (433 `EXIT=1` run1, 930 `EXIT=0` run2); run2 `— PASS`=9, `— FAIL`=0; results.json `pass=9 fail=0` | `uat-wt7-uat.log` |
| 2 | examples-tests | 0 | 4/0 | **verified** — `EXIT=0` บรรทัดเดียว; `SUBEXITS cmd1=0 cmd2=0 cmd3=0 cmd4=0` | `uat-examples-tests.log` |
| 3 | smoke-sqlite | 0 | 1/0 | **verified** — `EXIT=0`, `SMOKE OK` + `smoke: all runs passed` | `uat-smoke-sqlite.log` |
| 4 | pw-home | 0 | 6/0 | **verified** — `EXIT=0`, `6 passed (12.3s)`, ไม่มีบรรทัด failed | `uat-pw-home.log` |
| 5 | pw-dashboard | 0 | 39/0 | **verified** — `EXIT=0`, `39 passed (42.0s)` | `uat-pw-dashboard.log` |
| 6 | pw-wt5 | 0 | 5/0 | **verified** — `EXIT=0`, `5 passed (10.8s)` (ขอบเขต 2 spec files — ดู B6) | `uat-pw-wt5.log` |
| 7 | smoke-pg | 0 | 1/0 | **verified** — `EXIT=0`, header postgres + `smoke: all runs passed` | `uat-smoke-pg.log` |
| 8 | e2e-full | 0 | 18/0 | **verified** — `EXIT=0` (บรรทัด 23); แถวผล 18 แถว (xpay 8 + thai 10) exit≠0 = 0 แถว | `uat-e2e-full.log` |
| 9 | ci-checks | 0 | 1/0 | **verified** — `EXIT=0` (บรรทัด 286), `==> ci.sh checks: OK` | `uat-ci-checks.log` |
| 10 | go-regression | 0 | 2/0 | **verified** — `EXIT=0`, `SUBEXITS sqlite=0 all=0`, ไม่มี `FAIL`/`panic`/`DATA RACE` | `uat-go-regression.log` |
| 11 | dw-sandbox-ui | 0 | 14/0 | **verified** — run2 `EXIT=0` (บรรทัด 62), `[ok]`=14 `[FAIL]`=0, `checks_failed=0`; run1 `EXIT=1` (harness bug ผู้รัน) | `uat-dw-sandbox-ui.log` |
| 12 | pt-manual-ui | 0 | 18/0 | **unconfirmed (จำนวน pass)** — exit=0 + `checks_failed=0` ตรง (run2 บรรทัด 96/94); แต่ run2 มี `[ok]`=**19** บรรทัด (0 `[FAIL]`) ≠ รายงาน 18 → จำนวน pass ยืนยันไม่ได้; failed=0 ยืนยันได้ | `uat-pt-manual-ui.log` |
| 13 | pp-checkout | 1 | 0/0 | **unconfirmed (pass/fail)** — `EXIT=1` ทั้ง run1 (บรรทัด 16) และ run2 (บรรทัด 52) ตรง; แต่ run2 มี `[ok]`=3, `[FAIL]`=11, `checks_failed=11` (บรรทัด 50) ≠ รายงาน 0/0 → รายงานตาม log: ความพยายามสุดท้ายล้ม 11 checks | `uat-pp-checkout.log` |

สรุป: **11/13 ชุด verified ตรงทุกตัวเลข; 2 ชุด (pt-manual-ui, pp-checkout) ตัวเลข pass/fail ไม่ตรง log → ทำเครื่องหมาย unconfirmed ห้ามปิดบัง**

ผลรวมตามที่รายงาน (ไม่แก้ไข): exit=0 จำนวน 12 ชุด, exit=1 จำนวน 1 ชุด (pp-checkout)

---

### 8. วิธีเก็บหลักฐานและรายงานผล

#### 8.1 redaction บังคับก่อนแชร์ log

`scripts/e2e-full.sh:41` sed อัตโนมัติทุก per-stage log:

```bash
sed -E 's/(pmx_(test|live)_(sk|pk)_|whsec_)[A-Za-z0-9+\/_=-]+/[redacted]/g; s#postgres(ql)?://[^[:space:]]+#[redacted PostgreSQL URL]#g; s/("setup_code":")[^"]+/\1[redacted]/g' "$raw" > "$log"
```

ครอบคลุม: API keys (`pmx_test_*`/`pmx_live_*`), webhook secrets (`whsec_`), connection strings, `setup_code` — **ใช้ sed บรรทัดนี้กับ log ก่อนส่งออกนอกระบบทุกครั้ง**

#### 8.2 บันทึกต่อชุด (บังคับ)

ทุกชุดต้องมี: (1) คำสั่งจริงที่ copy-paste ได้, (2) exit code จริง, (3) output/สรุปจริง, (4) path ของ log — เขียนลง `.re/round2/logs/uat-<id>.log` ด้วย `tee` หรือ redirect พร้อม `echo "exit=$?"` ท้ายคำสั่ง (รูปแบบที่ใช้จริงในรอบนี้)

#### 8.3 ห้ามแต่งตัวเลข/ผลเทส

- ห้ามแก้ `results.json`, ห้ามปิดบัง run ที่ล้ม (run1 ของ wt7/dw/pt ถูกบันทึก `EXIT=1` ไว้ใน log เดียวกัน)
- ผลที่นับไม่ตรง (§7 rows 12-13) ต้องรายงานเป็น unconfirmed พร้อมตัวเลขที่พบจริง

#### 8.4 รายงาน gate

ตาราง G01–G21: ทุกแถวมี verdict (PASS/FAIL/BLOCKED/NOT_APPLICABLE) + เหตุผล; **ทุกค่าที่ไม่ใช่ PASS ต้องมีเหตุผล** (`docs/QA-PLAN.md:69` — บันทึก gate id, verdict, คำสั่ง, exit code, output หรือเหตุผล)

---

### 9. ชุดที่ถูกบล็อกและ owner decision ที่ต้องขอ

| รายการ | สถานะ | ต้องขออะไร | อ้างอิง |
|---|---|---|---|
| pp-checkout (promptpay-checkout ในชุด UAT) | **BLOCKED** — รัน 2 ครั้ง exit=1 ทั้งคู่ (guard ไม่มี credentials) | test origin/key ของ xPay Thai + connector promptpay (D-level decision) | `checkpoints/WT7.md:45`, `evidence/WT7.md:137`, guard `examples/promptpay-checkout/main.go:191,196` |
| wt5-e2e-flow.e2e.ts (13 tests) | ไม่อยู่ใน candidate — รันจากที่นี่ไม่ได้ | ย้าย/merge จาก worktree `/tmp/xpay-r2-e2e` @ `fd4e2759` (branch `integration/wt5-e2e`) | `git worktree list` |
| D01 provider sandbox | owner decision ค้าง | กฎ manuals/sandbox/payment verification ของ AutoPeer | `.planning/DECISIONS-REQUIRED.md:11` |
| D06 real-money enablement | owner decision ค้าง | jurisdiction/AML/KYC + หลักฐานเปิดเงินจริง (นอกขอบเขตคู่มือนี้ทั้งหมด) | `.planning/DECISIONS-REQUIRED.md:11` |
| D08 k6/UAT capacity | owner decision ค้าง | k6 thresholds + ข้อกำหนด capacity สำหรับ perf acceptance | `.planning/DECISIONS-REQUIRED.md:11`, `docs/QA-PLAN.md:64` |
| Platform E2E-001–030 | ยังไม่สร้าง — อยู่ Phase 10–11 ของ platform | ส่งงานถึง phase ดังกล่าวก่อน | `docs/QA-PLAN.md:54` (platform scope E2E-001–030) |

---

### 10. Gap ที่ทราบล่วงหน้า (ต้องรายงานตรง ๆ ไม่ปกปิด)

1. **`webhook_retry_schedule` ยังไม่ต่อเข้า outbound** — dashboard บันทึกค่าได้ แต่ `outbound.New` ที่ `pkg/hub/xpay.go:273` ไม่ส่ง `RetrySchedule` → ใช้ default ~60 วิ (พิสูจน์ใน UAT-06: ตั้ง [0,1] แล้ว retry ยัง ~60 วิ) — `evidence/WT7.md:99`, SCENARIOS.md:95
2. **หน้า recon default กรองเฉพาะ open** — ต้องดู `?state=all` เห็น item ที่ auto-fix แล้ว (`internal/dashboard/recon.go:127-131`) — `evidence/WT7.md:100`, SCENARIOS.md:114
3. **ตัวอย่างทั้งสามยังไม่มี authentication/persistence/per-user isolation** — ยังไม่ผ่านเกณฑ์ใช้กับลูกค้าจริง (grep auth exit=1 ทั้งสามตัว) — `evidence/WT7.md:129`
4. **UAT-05: hub ยังไม่ commit ในรันอ้างอิง** — บันทึกไว้ตามตรงใน SCENARIOS.md (ผล run อ้างอิงเดิม count=0 เพราะ hub ยังไม่ commit) — `evidence/WT7.md:81`
5. **platform (`xpay-platform/`) ยังไม่มี UI** — ชุด UAT ฝั่ง Rust ทั้งหมด (E2E-001–030) ยังไม่ได้สร้าง (Phase 10–11)
6. **pt-manual-ui/pp-checkout ตัวเลขไม่ตรง log** — §7 unconfirmed ทั้งสองรายการ (ห้ามปิดบัง)
7. **wt7-uat path sensitivity** — `/tmp` vs `/private/tmp` + env PWD ทำให้ `go run` ล้มได้ (§5 A1) — ใช้ path จริงเสมอ
8. **8080 ถูก process อื่นยึด** บนเครื่องรันจริง (xerp-serv pid 1494) — manual hub ต้องแพลนพอร์ตสำรอง

---

### 11. Troubleshooting

| อาการ | สาเหตุ/ตรวจ | วิธีแก้ |
|---|---|---|
| `e2e-full.sh` exit 1 ทันที + ข้อความ `Initialize paymux-thai at the parent checkout's pinned commit` | submodule pin ไม่ตรง (`e2e-full.sh:8-13`) | ตรวจ `git rev-parse HEAD:paymux-thai` vs `git -C paymux-thai rev-parse HEAD` ให้เท่ากัน (`4d1843e…`) ก่อนรัน |
| `address already in use` / suite ชนพอร์ต | มี process ค้าง หรือพอร์ตคงที่ถูกยึด | `lsof -nP -iTCP:<port> -sTCP:LISTEN`; ชุด manual เปลี่ยนพอร์ต (รันจริง: 8080→18080); อย่า kill process ที่ไม่ใช่ของคุณ |
| PG ไม่ขึ้น / `never served a query` | container ไม่พร้อม หรือ context ผิด | ดู `docker logs <cid>` — รูปแบบการรายงานของ Makefile:101-111 (message + `docker logs … tail` แล้ว exit 1); เช็ค `docker context show` = orbstack |
| `Executable doesn't exist … chromium-headless-shell` | แคช playwright ไม่มี rev ที่ต้องการ | `cd frontend && bun x playwright install chromium-headless-shell` (ต้องได้ rev 1248 ตาม playwright-core 1.64.1) |
| ต้องรัน SQL บน PG แต่ `psql: command not found` | เครื่องไม่มี psql | ใช้ `scripts/e2e-psql.sh` (docker exec) + export `XPAY_SMOKE_PSQL=$PWD/scripts/e2e-psql.sh` หรือ `E2E_PG_CONTAINER` ตามชุด; `make test-pg` มี psql ของ container เอง |
| staticcheck/govulncheck ล้ม (โหลด module ไม่ได้) | ไม่มี network/module cache | `ci.sh:125-135` ใช้ `go run honnef.co/go/tools/cmd/staticcheck@v0.8.2` และ `golang.org/x/vuln/cmd/govulncheck@v1.9.0` — ต้อง online ครั้งแรกหรือมี cache (รอบนี้ผ่านทั้งคู่) |
| UAT ใช้ bin เก่ากว่า HEAD | `uat/run.sh:14-17` ข้าม build เมื่อ `bin/xpay` มีอยู่ | `go build -o bin/xpay ./cmd/xpay` ก่อนรันเสมอ แล้วเช็ค `./bin/xpay version` |
| `go run … outside main module` (wt7) | env PWD กับ path จริงไม่สอด (`/tmp` vs `/private/tmp`) | รันด้วย path จริง `/private/tmp/xpay-r2-candidate` (§5 A1) |
| ผลเทสหาย/ไม่ครบ | รันซ้อนกันเขียน build output เดียวกัน | งด `make kill/dev/clean` (§4.4) + รันตามลำดับ §3 |

---

### 12. การรันซ้ำและการปิดรอบ

#### 12.1 regression หลังแก้โค้ด

```bash
cd /tmp/xpay-r2-candidate
bash scripts/ci.sh checks      # ต้องได้ ==> ci.sh checks: OK
make test                      # sqlite, exit 0
make test-all                  # sqlite + PG (ephemeral container), exit 0
```

แล้วรันชุดที่กระทบ (browser ตามลำดับ §3) — เก็บ log แบบ §8.2

#### 12.2 เทียบผลข้ามรัน

- `examples/payment-tester/uat/results.json` — `amount`/`order_ref` คงที่มาจาก fixtures (`uat/fixtures/*.json`: success=49900/`uat-success-1`, duplicate=49900/`uat-dup-1`, retry=49900/`uat-retry-1`, timeout=49900/`uat-timeout-1`, wrong amount=-100/0, refund_over=999999) → รันใหม่ต้องเห็นค่าเหล่านี้เท่าเดิม
- e2e-full: `revisions.txt` (parent + thai commit) ใน dir ผลลัพธ์ (`e2e-full.sh:20`) ใช้ยืนยันว่ารันบน commit เดียวกัน
- เทียบ `summary.tsv` แถวต่อแถว (repo/backend/scenario/exit/log)

#### 12.3 เกณฑ์ปิดรอบ UAT

1. ทุกชุดใน §3 รันครบ (หรือมีสถานะ BLOCKED พร้อม owner decision อ้างอิง §9)
2. ตารางผล (§7) อัปเดตด้วยผลรันจริง + exit จริง + log path — ไม่มีตัวเลขที่ยัง unconfirmed โดยไม่มีหมายเหตุ
3. **G21 aggregate**: ตาราง G01–G21 verdict ครบถ้วนทุกแถว พร้อม**เหตุผลของทุกค่าที่ไม่ใช่ PASS** (`docs/QA-PLAN.md:56,69`)
4. Gap §10 ทั้งหมดถูกรายงานต่อเจ้าของ (ไม่ปกปิด)

---

### 13. ภาคผนวก

#### A. คำสั่ง redaction (ใช้ก่อนแชร์ log)

```bash
# แบบเดียวกับ scripts/e2e-full.sh:41
sed -E 's/(pmx_(test|live)_(sk|pk)_|whsec_)[A-Za-z0-9+\/_=-]+/[redacted]/g; s#postgres(ql)?://[^[:space:]]+#[redacted PostgreSQL URL]#g; s/("setup_code":")[^"]+/\1[redacted]/g' raw.log > safe.log
```

#### B. ตำแหน่ง log/evidence ทั้งหมดของรอบ (2026-12-09)

- **ผลรัน 13 ชุด:** `/Volumes/M2_1TB/xdev/xPay/.re/round2/logs/uat-*.log` (wt7-uat, examples-tests, smoke-sqlite, pw-home, pw-dashboard, pw-wt5, smoke-pg, e2e-full, ci-checks, go-regression, dw-sandbox-ui, pt-manual-ui, pp-checkout)
- **ผลผลิตชุด wt7:** `/tmp/xpay-r2-candidate/examples/payment-tester/uat/results.json`
- **ผลลัพธ์ e2e-full:** mktemp dir พิมพ์ใน log (`E2E results: …` — `e2e-full.sh:22`) — รอบนี้ `/var/folders/…/T/xpay-e2e-full.DQ4qWq/` (summary.tsv, revisions.txt, *.log, *-traces/, *.json)
- **ของเดิมรอบ WT7:** `/Volumes/M2_1TB/xdev/xPay/.re/round2/evidence/WT7.md`, `/Volumes/M2_1TB/xdev/xPay/.re/round2/checkpoints/WT7.md`, `/Volumes/M2_1TB/xdev/xPay/.re/round2/logs/WT7-*.log` (WT7-uat-run1..5.log, WT7-go-test.log)
- **gates อื่นของรอบ:** `.re/round2/evidence/g09-g18-verdict-table.md`, `g19-wt5-e2e-integration.md`, `submodule-pin-4d1843e.md` ฯลฯ
- **traces/screenshots Playwright:** ภายใน dir ผลลัพธ์ของแต่ละชุด (`--output=…-traces` ใน e2e-full; ค่า default `frontend/test-results` สำหรับรัน standalone) + `frontend/playwright-report` (html reporter)

#### C. ตาราง backend ref path:line ที่อ้างใน SCENARIOS.md

| Scenario | Backend refs (ตามต้นฉบับ) |
|---|---|
| UAT-00 | `pkg/hub/xpay.go:273` (outbound), `internal/reconcile/reconcile.go:50` (AccountJob), `internal/settings/defs.go:182` (webhook_retry_schedule) |
| UAT-01 | `examples/payment-tester/internal/controller/http.go:24` (POST /pay), `…/service/payments.go:25-65` (Create + idempotency `orderRef+"-payment"`), `…/controller/http.go:28` (/return), `internal/paypage/sim.go:104-120` (action=succeed), `connectors/simulator/payments.go`, `internal/outbound/outbound.go:317` (webhook-id = event id) |
| UAT-02 | `examples/deposit-withdraw-sandbox/main.go:58-59` (withdraw > balance → `ยอดเงินไม่เพียงพอ`), `internal/core/refunds.go:131` (ErrRefundExceeds), `internal/httpapi/httpapi.go:389` (409 mapping) |
| UAT-03 | `examples/deposit-withdraw-sandbox/main.go:73-81,128-130` (parseAmount + 422), `internal/core/payments.go:113-114` (amount ≤ 0 → ErrInvalid), `internal/httpapi/payments.go:101-104`, `examples/payment-tester/internal/service/payments.go:26-28` |
| UAT-04 | `internal/httpapi/idempotency.go:49-70` (reserve + replay), `examples/deposit-withdraw-sandbox/main.go:50-52,69` (token map), `connectors/simulator` (Decide ซ้ำไม่ credit ซ้ำ), `internal/outbound/outbound.go:317` |
| UAT-05 | client timeout แบบเดียวกับ `examples/payment-tester/main.go:26` (30 วิ), `GET /v1/payments` นับจาก hub |
| UAT-06 | `internal/httpapi/idempotency.go:49-70`, `internal/outbound/outbound.go:37-39` (DefaultRetrySchedule), `internal/outbound/outbound.go:317`, `internal/outbound/outbound.go:296+` (retry), `internal/jobs/queue.go:37,60-61` |
| UAT-07 | SQLite ผ่าน `XPAY_DATABASE_URL`, `examples/deposit-withdraw-sandbox/main.go:40-45` (in-memory), `examples/payment-tester/README.md` |
| UAT-08 | `internal/dashboard/recon.go:43` (route run), `internal/reconcile/reconcile.go:50,241-263`, `internal/store/recon.go:205-210`, `connectors/simulator/payments.go:234`, `internal/recon/recon.go:8` (KindStatusMismatch), กรอบ default `internal/dashboard/recon.go:127-131` |

(ทุกบรรทัดคัดจาก SCENARIOS.md บรรทัด 23/38/49/60/71/82/93/105/114/116 — อ่านจริงในรอบเขียนคู่มือ)

#### D. นิยามระดับผล

| ระดับ | ความหมาย | ตัวอย่างในคู่มือนี้ |
|---|---|---|
| **Demo** | รันบนเครื่องเดียวด้วย SQLite + Simulator + test mode ไม่มีหลักฐานความถูกต้องเชิงบัญชีเต็มรูปแบบ | ตัวอย่างใน `examples/` ที่ยังไม่มี auth/persistence (§10.3) |
| **Provider Sandbox** | ต่อกับ sandbox จริงของ provider (กติกา/URL/keys จริงของฝั่ง provider) — **ยังไม่อยู่ในรอบนี้** (ติด D01) | promptpay-checkout ที่ต้อง origin/key จริง (§9) |
| **UAT (รอบนี้)** | User acceptance บน local demo/sandbox: flow จริงครบวงจรบน hub + simulator + PG ใน Docker เก็บหลักฐานต่อชุด — **ยังไม่ใช่เงินจริง ไม่ใช่ production** | 13 ชุดใน §3–§7 |
| **Production** | ระบบชำระเงินจริง — **ห้ามแตะเด็ดขาด** ในคู่มือชุดนี้ (ข้อห้ามหน้าปก) | — |

---

*คู่มือนี้สร้างจากรันจริงรอบ 2026-12-09 บน candidate @ 758cc031 — ทุกคำสั่ง/ตัวเลขอ้างจาก log จริงที่ระบุ; รายการที่ตรวจซ้ำไม่ตรงถูกระบุเป็น unconfirmed (§7) ไม่มีการแต่งผลเทส*
