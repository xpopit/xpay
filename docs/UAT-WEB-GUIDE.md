# คู่มือ UAT ผ่านเว็บบน 10.252.1.2 (web-only)

คู่มือใช้งานจริงสำหรับรัน UAT เต็มแอป xPay ซ้ำด้วยตัวเอง — ทุกขั้นตอนขับด้วยเบราว์เซอร์บน
6 web surface ที่ `10.252.1.2` เท่านั้น ไม่มีการยิง API ด้วย curl เพื่อ "ทำให้ผ่าน"

- ผลรันรอบล่าสุด (74 scenarios, ปิดครบ 2026-12-15): `out/uat-100-report.md` (gitignored)
- คู่มือ UAT แบบเดิม (CLI suites 13 ชุด): [UAT-GUIDE.md](UAT-GUIDE.md)
- URL มาตรฐาน/สภาพแวดล้อม: [UAT-ENV.md](UAT-ENV.md) · คู่มือผู้ใช้ภาษาไทย: [xpay-guide-th.md](xpay-guide-th.md)
- ตารางตรวจสอบดั้งเดิม (หลักฐาน CLI): [UAT-CHECKLIST.md](UAT-CHECKLIST.md)

## 1. หลักการ 3 ข้อ (ห้ามฝ่าฝืน)

1. **ขับเว็บเท่านั้น** — ทุก scenario ทำผ่านหน้าเว็บจริงด้วย Playwright headless (กรอก/คลิก/อ่านผลจากหน้า)
   curl ใช้ได้เฉพาะเตรียมสภาพแวดล้อม (health check, อ่าน setup_code จาก log) เท่านั้น
2. **test mode / simulator เท่านั้น** — ห้ามแตะระบบชำระเงินจริง ห้ามแตะ connector จริง
3. **ห้ามปั้นผล** — ทุกแถวมี screenshot + `steps.json` เป็นหลักฐานจริง ไม่มีหลักฐาน → เขียนว่าไม่มี/ยังไม่รันตรง ๆ

## 2. สภาพแวดล้อม

### 2.1 หน้าทั้ง 6 (ขอบเขต UAT)

| # | หน้า | URL | จำนวน scenario |
| --- | --- | --- | --- |
| 1 | เว็บไซต์ xPay | `http://10.252.1.2:8051` | 7 |
| 2 | xPay Hub dashboard | `https://10.252.1.2:18080` | 29 |
| 3 | เว็บไซต์ xPay Thai | `http://10.252.1.2:8052` | 7 |
| 4 | xPay Thai dashboard | `https://10.252.1.2:8081` | 23 |
| 5 | PromptPay checkout | `http://10.252.1.2:8061` | 4 |
| 6 | ฝาก–ถอน sandbox | `http://10.252.1.2:8060` | 4 |

hub ทั้งสองเป็น HTTPS ด้วย self-signed cert (CN=10.252.1.2) — Playwright ต้องตั้ง
`ignoreHTTPSErrors: true` · plain HTTP ต่อ port 18080/8081 จะได้ 400 ต้องใช้ `https://`

### 2.2 Containers และ volumes

Compose project `xpay-dev` บน daemon ของ 10.252.1.2: `xpay-dev-proxy-1` (nginx หน้า 8081+18080),
`xpay-dev-hub-1`, `xpay-dev-thai-1`, `xpay-dev-home-1`, `xpay-dev-thai-home-1`,
`xpay-dev-checkout-1`, `xpay-dev-sandbox-1`

**ห้ามเด็ดขาด:** `docker volume rm` / `docker compose down -v` กับ volume ของ `xpay-dev_*`
(`hub-data`, `hub-key`, `thai-data`, `thai-key`, `checkout-key`) — ข้อมูล UAT ทั้งหมดอยู่ที่นี่

### 2.3 ข้อจำกัดที่รู้แล้ว (ณ 2026-12-15)

- **`compose.yaml` หาย** (เคยอยู่ `/tmp/xpay-deploy-8060/compose.yaml` บน host — ตรวจแล้วไม่มีแล้ว)
  → ห้ามใช้ `compose down/up` กับ stack นี้ และยังไม่มี recovery procedure ที่ทดสอบแล้วถ้า container ล้ม
- Docker daemon เปิด plain TCP `tcp://10.252.1.2:2375` ไม่มี TLS/auth — ใช้ได้ผ่าน
  `DOCKER_HOST=tcp://10.252.1.2:2375` หรือ `docker --context xerp2052` หรือ `ssh 10.252.1.2 'docker ...'`
  **ห้ามใช้ docker daemon บนเครื่องแมค** (rule `.cursor/rules/docker-remote-only.mdc`)
- OUTBOUND DNS บน server ขัดข้องบางชื่อ (fbil.org.in, frankfurter.dev, smee.io, api.github.com)
  — FX feed / webhook delivery / update check อาจว่างหรือ error ไม่ใช่ failure ของหน้าเว็บ
- stack อื่นบน host เดียวกัน (cmms, superset, pg18, iota…) ห้ามแตะ

## 3. เตรียมก่อนรัน

- **เครื่องมือ:** repo checkout นี้, `ssh 10.252.1.2` (key-based ใช้ได้), Node (มี Playwright แล้วใน
  `frontend/node_modules`), `go` สำหรับเทสต์ตอนแก้โค้ด
- **credentials (test เท่านั้น — ทั้งคู่อยู่ในไฟล์ gitignored ห้ามคัดลอกเข้าเอกสาร):**
  - อีเมล/รหัสผ่าน admin: ดู `out/uat-scripts/hub-xpay-r3/harness.mjs` (บรรทัด `ADMIN_EMAIL`/`ADMIN_PASS`)
  - **TOTP สองตัว แยกคนละ hub ใช้สลับกันไม่ได้:**
    - hub Thai `8081` → ค่าปัจจุบันอยู่ใน `out/uat-evidence/totp-current.txt`
    - hub xPay `18080` → ค่าอยู่ใน `out/uat-scripts/hub-xpay-r3/harness.mjs` (`TOTP_SECRET`)
  - ใช้ผิดตัวจะได้ `Invalid code` เสมอ — ยืนยันแล้วทั้งสองทาง
- **TOTP + login ผ่าน curl (ทดสอบแล้ว — ต้องส่ง `csrf` ทุกครั้ง มิฉะนั้นได้ 403):**

```bash
# สร้างรหัส 6 หลักจาก secret (RFC 6238, SHA1) — หน้าต่าง 30 วินาที
gen() { node -e '
const crypto=require("node:crypto");
function b32(s){s=s.toUpperCase().replace(/=+$/,"");const A="ABCDEFGHIJKLMNOPQRSTUVWXYZ234567";
const out=[];let buf=0,bits=0;for(const c of s){const v=A.indexOf(c);if(v<0)continue;
buf=(buf<<5)|v;bits+=5;if(bits>=8){bits-=8;out.push((buf>>bits)&255);}}return Buffer.from(out);}
const key=b32(process.argv[1]); const t=Math.floor(Date.now()/30);
const b=Buffer.alloc(8); b.writeBigUInt64BE(BigInt(t));
const h=crypto.createHmac("sha1",key).update(b).digest(); const o=h[19]&15;
console.log(((h.readUInt32BE(o)&0x7fffffff)%1000000).toString().padStart(6,"0"));' "$1"; }

HUB=https://10.252.1.2:8081   # เปลี่ยนเป็น https://10.252.1.2:18080 ต้องใช้ TOTP ของ hub นั้น
SECRET=$(grep -oE '[A-Z2-7]{32}' out/uat-evidence/totp-current.txt | head -1)
rm -f /tmp/uatjar.txt
CSRF1=$(curl -sk -c /tmp/uatjar.txt "$HUB/dashboard/login" | grep -oE 'name="csrf" value="[^"]+"' | sed 's/.*value="//;s/"//')
curl -sk -b /tmp/uatjar.txt -c /tmp/uatjar.txt -X POST --data-urlencode "csrf=$CSRF1" \
  --data-urlencode "email=uat-admin@xpay.local" --data-urlencode "password=…(จาก harness)" \
  -o /dev/null -w "login=%{http_code}\n" "$HUB/dashboard/login"          # ต้องได้ 303 → /dashboard/login/totp
CSRF2=$(curl -sk -b /tmp/uatjar.txt -c /tmp/uatjar.txt "$HUB/dashboard/login/totp" | grep -oE 'name="csrf" value="[^"]+"' | sed 's/.*value="//;s/"//')
curl -sk -b /tmp/uatjar.txt -c /tmp/uatjar.txt -X POST --data-urlencode "csrf=$CSRF2" \
  --data-urlencode "code=$(gen "$SECRET")" -o /dev/null -w "totp=%{http_code} loc=%{redirect_url}\n" \
  "$HUB/dashboard/login/totp"                                             # ต้องได้ 303 → /dashboard/
```

หมายเหตุ: ถ้ามั่นใจว่ารหสถูกแล้วยังได้ `Invalid code` ให้รอไม่กี่วินาทีแล้วยิงใหม่ (หน้าต่าง 30s
ตัดขอบได้) — วัด `Date` header ของ server เทียบ clock เครื่องก่อนถ้าสงสัย skew

## 4. ตรวจสุขภาพก่อนรัน (ทำทุกครั้ง)

```bash
for u in http://10.252.1.2:8051/ http://10.252.1.2:8052/ http://10.252.1.2:8060/ \
         http://10.252.1.2:8061/ https://10.252.1.2:18080/healthz https://10.252.1.2:8081/healthz; do
  curl -skf -m 10 -o /dev/null -w "%{http_code} $u\n" "$u" || echo "FAIL $u"
done
```

**กับดักที่ผ่านการทดสอบแล้ว:** อย่ารวมหลาย URL ใน `curl` คำสั่งเดียวแล้วเชื่อ exit code —
curl หลาย URL + `-f` คืน exit 0 ได้แม้ URL แรกล้ม และ `-o /dev/null` มีผลกับ URL แรกเท่านั้น
( body ของ URL ถัดไป leak ขึ้น stdout ) ต้องวนทีละ URL เหมือนด้านบน หรือตรวจ `%{http_code}` ทุกบรรทัด

## 5. รัน UAT

### 5.1 โครงสร้างหลักฐาน

```
out/uat-evidence/round-<N>/<surface>/     # PNG ต่อ step + steps.json (array ของ {id, steps:[{action,result}]})
out/uat-scripts/<surface>-r<N>/           # สคริปต์ Playwright ที่รันจริง (เก็บไว้รันซ้ำ)
```

### 5.2 แพทเทิร์นสคริปต์ (คัดจาก harness ที่ใช้จริง)

```js
// out/uat-scripts/<name>/run.mjs — รัน: node out/uat-scripts/<name>/run.mjs
import { chromium } from '<repo>/frontend/node_modules/playwright/index.mjs'; // แก้พาธ repo ตัวเอง
import fs from 'node:fs'; import path from 'node:path';

const BASE = 'https://10.252.1.2:18080';
const EVID = '<repo>/out/uat-evidence/round-N/hub-xpay';
fs.mkdirSync(EVID, { recursive: true });

const browser = await chromium.launch({ headless: true });
const ctx = await browser.newContext({
  ignoreHTTPSErrors: true,                    // self-signed cert
  viewport: { width: 1440, height: 900 },
});
const page = await ctx.newPage();
page.setDefaultTimeout(20000);
// → ขั้นตอน scenario: goto/fill/click/expect ข้อความจากหน้าจริง
// → ทุก step: await page.screenshot({ path: `${EVID}/<id>-<step>.png` }) แล้ว append ลง steps.json
```

ตัวอย่างสคริปต์ที่รันจริงครบแล้ว (ดูเป็นเทมเพลตได้): `out/uat-scripts/hub-xpay-r3/harness.mjs`
(login + TOTP + state) · `out/uat-scripts/round-3-home/run.js` · `out/uat-scripts/home-thai/run-all.js`

### 5.3 ลำดับรัน (ผิดลำดับจะเจอ data ยังไม่พร้อมแล้วเข้าใจผิดว่า fail)

1. hub-xpay: `01 → 02 → 36 → 17 → 03 → 04 → 05 → 06 → 14 → 37 → 08 → 07 → 09 → 10 → 11 → 13 → 12 → 15 → 42 → 16 → 18 → 19 → 38 → 39 → 40 → 41 → 43 → 44 → 45`
2. checkout-01 → hub-thai-05/07 → hub-thai-06 → checkout-03/04 → hub-thai-08
3. hub-thai dashboard `13..26` หลัง hub-thai-02
4. sandbox `01 → 02 → 03 → 04`
5. home-xpay / home-thai (อิสระ รันตอนไหนก็ได้)

รายการ scenario เต็ม 74 แถวพร้อม expected ผล: ดูตาราง §3 ของ `out/uat-100-report.md`

### 5.4 การคืนค่า state

- settings / routing / theme / override: **จดค่าเดิมก่อนแก้ แล้วคืนหลังตรวจ** (บันทึกลง steps.json)
- payment / refund / payment link ที่สร้างไปแล้ว = test-state ถาวร คืนไม่ได้ ยอมรับได้
- ถ้าแก้ค่าร่วมของ stack (เช่น routing rule ระดับ org) ต้องบันทึกวิธีคืนเดิมไว้ในผล

## 6. พฤติกรรมที่ต้องรู้ก่อนตีความ (อย่าเพิ่งฟันธงว่าบั๊ก)

1. **THB ใช้ได้ใน test mode แล้ว** — simulator รองรับ `INR/USD/BDT/THB` ตั้งแต่ commit
   `c834ac86` (2026-12-15) ถ้าเจอ `Payment unavailable — No payment method is available` กับ THB
   ให้เช็กก่อนว่า deploy รอบนั้นรวม fix นี้หรือยัง (เดิมเป็นข้อจำกัด design: ไม่มี FX, connector จริงห้ามแตะ)
2. **`/setup` ตอบ 404 เมื่อมีผู้ใช้แล้ว = by design** — `internal/dashboard/setup.go:21-25`
   ("Once a /user exists /setup answers 404 for good") scenario first-run รันซ้ำไม่ได้บน hub ที่เซ็ตอัปแล้ว
   → ปิดเป็น NOT_APPLICABLE พร้อมหลักฐาน equivalent (ล็อกอินเดิมเข้า dashboard ได้)
3. **ฟิลด์ secret ในฟอร์ม provider เป็น write-only โดย design** — เทสต์
   `TestProviderSecretsAreWriteOnly` บังคับห้าม echo ค่า; placeholder บอกสถานะแทน:
   `secret` = ยังไม่มีค่า, **`set - leave blank to keep` = มีค่าแล้ว** และ blank ตอน save = คงค่าเดิม
   (ล้างค่า secret ผ่านฟอร์มไม่ได้ — บันทึกเป็น observation ไม่ใช่ failure)
4. **SSO/OIDC ไม่มี UI ตั้งค่า** — เปิดด้วย env `XPAY_OIDC_*` เท่านั้น (`internal/config/config.go`
   `OIDCEnabled()`); รอบ UAT ไม่มี env นี้ → รายงาน **NOT_CONFIGURED** ตามที่
   `docs/th-modules.md` §SSO และ `docs/UAT-CHECKLIST.md` §11.7 อนุญาต (REQ UAT-10 เขียนว่า "if configured")
5. **`document.title` ของหน้า home เปลี่ยนหลังโหลด** — static HTML ฝัง `<title>xPay · …` แต่ JS เขียนใหม่เป็น
   `… · xPay` หลัง hydration (`frontend/home/src/main.tsx` + `paymux-thai/frontend/home/src/main.tsx`)
   โดยมี unit test ยืนยันค่า runtime (`main-entry.spec.tsx:74`) — **ค่า expected สำหรับ check = ค่า runtime**
6. **known-fail overflow ของ `frontend/home/tests/home.spec.ts:102-106` ไม่ปรากฏบน deployed site** —
   รอบ 3 ตรวจ dark mode × 5 ความกว้าง (1440/1024/768/390/360) = fits ทุกคู่ ทั้ง 8051/8052
   (ชุด `test:home` ชี้ local build ไม่ใช่ deployed — อย่าเหมาว่าเทสต์ local แทนของ live ได้)

## 7. เมื่อเจอ scenario ไม่ผ่าน

ลำดับ: **repro ก่อน → root cause → แก้最小 diff → เทสต์ → deploy → health gate → รันซ้ำเฉพาะที่พลาด**

1. **Reproduce** ด้วยตัวเอง (รันสคริปต์/สังเกตหน้าจนเห็น error จริง) — ห้ามแก้จากคำบอกเล่า
2. **แก้โค้ด** ใน repo นี้ — ห้ามแก้ผลเทสต์ให้ผ่าน, ห้าม commit เอง, ห้ามเพิ่ม AI attribution
3. **เทสต์เป้าหมาย** (รันก่อน commit เสมอ):

```bash
# main repo
go test -count=1 ./connectors/simulator/ ./internal/apidocs/ ./pkg/hub/
gofmt -l <paths ที่แตะ> && go vet ./<paths ที่แตะ>
# paymux-thai (submodule)
go test -count=1 ./internal/apidocs/ ./pkg/hub/
# มี 1 failure เดิมที่รู้อยู่แล้ว: internal/memorycheck TestContextPolicy
# (stats .planning/REQUIREMENTS.md ที่ไม่มีใน checkout นี้) — pre-existing ไม่เกี่ยวกับ diff
```

4. **Deploy ขึ้น 10.252.1.2** (วิธีที่ใช้จริงในรอบ 2026-12-14/15 — compose ใช้ไม่ได้แล้ว):
   - **ทางเร็ว (ใช้กับ home):** build binary ใหม่ → `docker cp` เข้า container → restart container
     (ไม่แตะ volume) → ตรวจ endpoint ที่เกี่ยว
   - **ทาง rebuild image (ใช้กับ hub/thai):** build image `xpay-local/{hub,thai}:dev` ใหม่
     โดยคง **Config/Env ทุก field เท่า image เดิม** (เทียบจาก `docker inspect`) → recreate เฉพาะ
     container ที่เกี่ยวข้อง → `nginx -s reload` ใน `xpay-dev-proxy-1`
   - ช่องทาง docker: `ssh 10.252.1.2 'docker …'` หรือ `DOCKER_HOST=tcp://10.252.1.2:2375`
   - **ห้าม:** `compose down/up`, `volume rm`, แตะ container ของ stack อื่น
5. **Health gate หลัง deploy** — วน §4 ทุก URL ต้อง 200 ทุกตัว
6. **รันซ้ำ scenario ที่พลาด** (ถ้า deploy แตะหลายหน้า รันซ้ำทุกหน้าที่กระทบ)
7. **ติด decision ของเจ้าของ** (owner decision) → ถามตรง ๆ แทนการเดา: รายการที่รู้อยู่แล้ว
   เช่น D01 (pp-checkout credentials), การเปิด SSO/OIDC จริง, coverage threshold ของ frontend

## 8. ตรวจหลักฐาน (ผู้ตรวจอิสระ)

- เปิดไฟล์หลักฐานจริงทุกแถวที่เคลม PASS — `steps.json` + PNG ต้องมีและเนื้อหาตรง
- **รี-run อย่างน้อย 1 scenario ต่อหน้า** ด้วยสคริปต์ของตัวเอง แล้วเทียบกับที่เคลม
- **ห้ามเชื่อ image Read tool เดี่ยว** — พิสูจน์แล้วว่าเสิร์ฟภาพผิดได้ (พบ 3 ครั้งในรอบ 2026-12-15)
  ให้ยืนยันด้วย `shasum -a 256` เทียบไฟล์ และตรวจเนื้อหาภาพด้วย python PIL pixel sampling
- 1 จุดไม่ตรง → ยังไม่ผ่านครบ (อย่าปั้นว่าผ่าน)

## 9. เกณฑ์ปิดงาน

- [ ] health ทั้ง 6 URL = 200 หลังทุกครั้งที่ deploy และตอนเริ่ม
- [ ] ทุก scenario = PASS หรือ NOT_APPLICABLE ที่ประกาศเหตุผลพร้อมหลักฐาน (ไม่มี FAIL/BLOCKED ที่ค้าง)
- [ ] evidence ครบ: PNG + `steps.json` ทุกแถวใต้ `out/uat-evidence/round-<N>/`
- [ ] เทสต์เป้าหมายของทุก diff exit 0 (ระบุ failure เดิมที่รู้อยู่ถ้ามี)
- [ ] `git status --porcelain` ว่างทั้ง main และ paymux-thai (หรือเหลือเฉพาะที่ตั้งใจ)
- [ ] รายงานผล (`out/uat-100-report.md`) อัปเดต พร้อม caveats ที่ยังค้าง
      (compose หาย, outbound DNS, D01, SSO ยัง NOT_CONFIGURED)

## A. คำสั่งลัด

```bash
# health 6 หน้า (ทีละ URL — ดู §4)
for u in http://10.252.1.2:8051/ http://10.252.1.2:8052/ http://10.252.1.2:8060/ \
         http://10.252.1.2:8061/ https://10.252.1.2:18080/healthz https://10.252.1.2:8081/healthz; do
  curl -skf -m 10 -o /dev/null -w "%{http_code} $u\n" "$u" || echo "FAIL $u"; done

# นับหลักฐานรอบล่าสุด
ls out/uat-evidence/round-*/ | wc -l; find out/uat-evidence -name '*.png' | wc -l

# docker บน host ผ่านช่องทางที่อนุญาต
ssh 10.252.1.2 'docker ps --format "{{.Names}} {{.Status}}"'

# เทสต์เป้าหมายก่อน commit
go test -count=1 ./connectors/simulator/ ./internal/apidocs/ ./pkg/hub/
```

## B. อ้างอิงผลรอบล่าสุด

- รายงานผลครบ: `out/uat-100-report.md` — ตารางผลต่อ scenario 74 แถว, ประวัติแก้ไข/ deploy 2 รอบ,
  รอบปิดจุดค้าง 3 รายการ, ผลตรวจอิสระ, caveats
- สอง workflow ที่รันจริง: `dwfrun-94f9b8f3` (3 รอบ, 72/75) และ `dwfrun-6676fc27` (รอบปิด + ยืนยันอิสระ)
- โค้ดที่เกิดจากรอบนี้ (commit แล้ว 2026-12-15, ยังไม่ push): `c834ac86` (simulator THB),
  `f16559fb` (capability matrix + paymux-thai pointer) — ฝั่ง paymux-thai: `dc7c5df`, `c813c83`
