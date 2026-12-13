# xPay UAT gate runs — บันทึกการรัน gate (Phase 7)

ทุกแถวมาจากรันจริงเท่านั้น — คัดลอกคำสั่ง + exit + สรุป output ได้; ไม่มีหลักฐาน → เขียน "ไม่มีหลักฐาน" ตรง ๆ ไม่เดา

- **target:** staging ตาม [UAT-ENV.md](UAT-ENV.md) section 1 (URL มาตรฐาน `http://127.0.0.1:18081`) — รันจาก root ของ repo วันที่ 2026-12-12
- **ขอบเขตรอบนี้ (v1):** smoke/CI subset ที่เจ้าของเลือกเอง — ไม่สร้าง automation ใหม่
- **log ชั่วคราว:** `/tmp/uat-p7-evidence.txt` (command + exit ทุกบรรทัด) และ `/tmp/uat-p7-*.log` — **ลบได้** สรุปถูกฝังในตารางด้านล่างแล้ว

## Legend (นิยาม 4 ค่า — จาก [.agents/skills/qa-gates/SKILL.md](../.agents/skills/qa-gates/SKILL.md) / [QA-PLAN.md](QA-PLAN.md))

| สถานะ | นิยาม |
| --- | --- |
| PASS | คำสั่งรันจบจริง exit 0 + output ตรงที่คาด |
| FAIL | รันแล้วผลล้ม (exit ไม่ใช่ 0 หรือ output ผิด) |
| BLOCKED | มีสิ่งกั้นระบุได้ (ขาด dependency / environment เสีย) — รันตอนนี้ก็ไม่ผ่าน |
| NOT_APPLICABLE | ไม่อยู่ในขอบเขตรอบนี้ |

**Redaction:** ก่อนวาง output ลงไฟล์นี้ รัน sed redaction จาก docs/UAT-GUIDE.md section 8.1 เสมอ (`scripts/e2e-full.sh:41` — ครอบคลุม `pmx_test_*`/`pmx_live_*`, `whsec_`, URL postgres, `setup_code`) — แถวในตารางนี้ผ่าน sed ดังกล่าวแล้ว ไม่มีค่าลับ/URL จริงหลงเหลือ

**หมายเหตุ exit ของแถวย่อย (ENV-02-4a / 4b):** ทั้งสอง exit มาจาก log ของคำสั่งเดียวที่รันจริง (`bash scripts/ci.sh checks`) — `scripts/ci.sh:28` เป็น `set -euo pipefail` ดังนั้น sub-check ทุกตัวก่อนตัวสุดท้ายจะต้อง exit 0 จึงไปถึง govulncheck ได้ (log บรรทัด 2–190 มีหัวข้อ `==>` ครบ 11 รายการ) ส่วน `exit=3` ของ govulncheck คือข้อความ `exit status 3` ที่พิมพ์จริงใน log (บรรทัด 328) — ทั้งคู่ถูกบันทึกเป็น `DERIVED-FROM-LOG` ใน `/tmp/uat-p7-evidence.txt` ไม่ใช่การรันแยก

## ตารางผลรัน

| ID | gate | คำสั่ง | exit | ผล/สรุป | สถานะ | เหตุผล (ถ้าไม่ใช่ PASS) |
| --- | --- | --- | --- | --- | --- | --- |
| ENV-02-0 | staging stack (compose up) | `docker compose --env-file deploy/staging.env -f deploy/docker-compose.staging.yml up -d` | 1 | `unable to get image 'xpay:staging': Cannot connect to the Docker daemon at tcp://10.252.1.2:2375` | BLOCKED | `DOCKER_HOST` ชี้ไปที่ daemon ที่เข้าไม่ถึง — สิ่งกั้นเป็น environment ไม่ใช่ตัว stack (healthz/readyz ทั้งคู่ exit 0) เจ้าของต้องแก้ docker host ก่อนสั่ง up ใหม่ |
| ENV-02-0 | staging stack (compose up) — รีรัน 2026-12-13 หลังเปิด OrbStack | `docker ps` → 0; `docker compose --env-file deploy/staging.env -f deploy/docker-compose.staging.yml ps` → 0 | 0 / 0 | `docker ps` exit 0 แสดง 3 containers รวม `xpay-staging-hub-1` (image `xpay:staging`, STATUS `Up …`); compose ps exit 0 แสดง `xpay-staging-hub-1` SERVICE `hub` STATUS `Up …` (`--format json` → `State":"running"`) และ **ไม่พบ** ข้อความ `Cannot connect to the Docker daemon` (`grep -F` → exit 1); `up -d` (คำสั่งแถวเดิม) → exit 0 สร้าง container ก่อนหน้า; เสริม `curl 127.0.0.1:18082/healthz` → `{"status":"ok"}` exit 0 | PASS | — |
| ENV-02-1 | staging healthz | `curl -fsS http://127.0.0.1:18081/healthz` | 0 | `{"status":"ok"}` | PASS | — |
| ENV-02-2 | staging readyz | `curl -fsS http://127.0.0.1:18081/readyz` | 0 | `{"status":"ready"}` | PASS | — |
| ENV-02-3 | G08 smoke (sqlite) | `env -u XPAY_TEST_POSTGRES_URL XPAY_SMOKE_SQLITE_ONLY=1 bash scripts/smoke.sh` | 0 | `SMOKE OK` + `smoke: all runs passed` (16.8 s, log `/tmp/uat-p7-smoke.log`) | PASS | — |
| ENV-02-4 | G02 checks (ชุดรวม) | `bash scripts/ci.sh checks` | 1 | ล้มที่ sub-check สุดท้าย `govulncheck`: `Your code is affected by 6 vulnerabilities from the Go standard library` + `exit status 3` (log `/tmp/uat-p7-checks.log` 328 บรรทัด) | FAIL | govulncheck พบช่องโหว่ standard library 6 รายการใน go1.27.4 (fixed in go1.27.5) — นอกขอบเขตแผนนี้ (ห้ามแก้โค้ด/แก้ script เพื่อให้ gate ผ่าน) |
| ENV-02-4a | G02 sub-checks ก่อน govulncheck (trailers, gofmt, react, examples, vet, go SDK, js SDK, apisnap, capmatrix, shard map, staticcheck) | `bash scripts/ci.sh checks` | 0 | log บรรทัด 2–190 ผ่านครบทุกหัวข้อ `==>` แล้วจึงถึง `==> govulncheck v1.9.0` (บรรทัด 192) — exit ดูวิธีสรุปด้านบน | PASS | — |
| ENV-02-4b | G02 govulncheck (sub-check ตัวที่ล้ม) | `bash scripts/ci.sh checks` | 3 | `Vulnerability #1..#6` (GO-2026-7052/7038/7037 … ทั้งหมดใน `net/http`, `encoding/json` ของ go1.27.4) + `exit status 3` | FAIL | ช่องโหว่ standard library ยังไม่ถูกแพตช์ใน go1.27.4 — ต้องอัปเดต toolchain หรือรอ go1.27.5 (นอกขอบเขตแผนนี้) |
| ENV-02-5 | browser e2e | `bash scripts/e2e-full.sh` | ไม่ได้รัน | — | NOT_APPLICABLE | รอบ v1 = smoke/CI subset (owner เลือก checklists มือ + smoke/CI) — ไม่บังคับในรอบนี้ |

**หมายเหตุ ENV-02-0 รีรัน (2026-12-13):** เปิด OrbStack แล้ว (`open -a OrbStack` → `docker ps` exit 0) — คำสั่งทั้งสองรันใน shell ที่ `DOCKER_HOST` **ไม่ได้ถูกตั้ง** (`env | grep -i docker` → ไม่พบ; `docker context show` → `orbstack`) จึงไม่ต้องแก้ profile. **ข้อควรระวังรีรัน:** `~/.zshrc:257` และ `~/.zprofile:6` export `DOCKER_HOST` ไป daemon อื่น (`tcp://10.252.1.2:2375` / `tcp://10.252.1.24:2375`) — ถ้ารันซ้ำใน interactive shell ที่ sourcing เหล่านั้น `compose ps` จะถามผิด daemon แล้วไม่เห็น hub (และ UAT-GUIDE.md §2.3 ห้ามใช้ `xerp2052` = 10.252.1.2 อยู่แล้ว); รีรันต้องอยู่ใน shell ที่ `DOCKER_HOST` ว่างหรือชี้ที่ OrbStack socket. ประเด็นที่ต้องรู้เพิ่ม:

- **ภาพ `xpay:staging` build ผ่าน temp Dockerfile นอก repo** (`/tmp/xpay-staging-build/`) เพราะที่ HEAD มีจุดบกพร่อง 2 อย่างที่ไม่แตะในงานนี้ (ห้ามแก้โค้ดเพื่อให้ gate ผ่าน): (1) base image `golang:1.27@sha256:5f1b98…` = go1.27.4 + `GOTOOLCHAIN=local` แต่ `go.mod:3` ต้องการ `go 1.27.5` → เพิ่ม `ENV GOTOOLCHAIN=auto` ในสำเนาชั่วคราว; (2) `deploy/docker/Dockerfile.dockerignore` กัน `docs/*` แต่ `docs/embed.go:15` embed `i18n` → เพิ่ม `!docs/i18n` ในสำเนาชั่วคราว. **repo ไม่มีไฟล์ใดถูกแก้** — ทั้งสองเป็นคนละเรื่องกับ ENV-02-0 (env) และควรแก้ในงาน build ต่างหาก
- **พอร์ต:** 18081/19100 ถูก host process ยึด (`paymux` xpay-thai-uat และ `xpay` PID 95988) จึงเพิ่ม key `XPAY_STAGING_PORT`, `XPAY_STAGING_INTERNAL_PORT`, `XPAY_STAGING_BASE_URL` ใน `deploy/staging.env` (gitignored, ไม่ commit) ชี้ไป 18082/19102 — แถว ENV-02-1/2 เดิม (healthz ที่ 18081) ยังชี้ host process เหมือนเดิม ไม่ได้แก้
- healthz ของ container ใหม่เช็คที่ `127.0.0.1:18082/healthz` → `{"status":"ok"}` exit 0
- **งาน `staging-rebuild-i18n` (2026-12-14): แก้ทั้ง 2 จุดข้างบนใน repo แล้ว** (แถว/ข้อความเดิมด้านบนคงไว้ตามจริงตามวันที่รัน) — (1) `deploy/docker/Dockerfile.dockerignore` เพิ่ม `!docs/i18n` + `!docs/i18n/**`; (2) `deploy/docker/Dockerfile` pin `golang:1.27.5@sha256:69a66737734b5ce5a8fd0d5f4a6f2cfa052d4c5771d9617947b0603680551deb` (`ARG GO_VERSION=1.27.5`) แทน digest go1.27.4 เดิม — ผล: `docker compose --env-file deploy/staging.env -f deploy/docker-compose.staging.yml up -d --build` → **exit 0** (`[build 4/8] go mod download` DONE 12.5s; `[build 8/8] go build` DONE 29.2s = step เดิมที่เคยล้มที่ `docs/embed.go:15`), image ใหม่ `sha256:4d1b65eb…` รันบน 18082/19102; healthz+readyz ที่ 18081 (host process `paymux`) และ 18082 (container ใหม่) exit 0 ทั้งคู่ — รายละเอียดเต็มที่ [UAT-ENV.md](UAT-ENV.md) section รีรัน 2026-12-14

## วิธีรันซ้ำ

คัดลอกคอลัมน์ "คำสั่ง" ของแถวใดก็ได้ไปรันจาก root ของ repo แล้วเทียบกับคอลัมน์ exit/ผล — ถ้าผลต่างจากตาราง ให้รายงานตามที่รันจริง ห้ามแก้ตารางให้เข้าฝั่งตัวเอง

---

*Phase: 07-uat-framework-staging · plan 02 (ENV-02)*
