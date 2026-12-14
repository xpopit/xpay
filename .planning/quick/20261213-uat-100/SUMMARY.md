# สรุป UAT 100% — รายงานจาก workflow

**คำตัดสิน:** ยังไม่ถึง 100% — งาน 10 ชิ้น: fixed 7 / accepted 2 / blocked 1
**หนี้ checklist:** 0 — 78/78 แถว PASS มี exit code literal ในช่องหลักฐาน (awk นับเอง: total_with_PASS=78, literal_exit=78, no_exit=0); แถว non-PASS ทั้งหมดมีเหตุผลรับได้ระบุชัด (แถว 6.1 owner-accepted SSRF policy + ตรวจ env จริง, แถว 2.2-2.10 SKIPPED live + tests exit 0 เพราะไม่มี sandbox credentials, แถว 7.1 NOT_CONFIGURED ตาม REQ ที่อนุญาต, §12 owner decision 2026-12-13 ให้ agent รัน); แถว "ยังไม่รัน" เหลือเฉพาะบรรทัดกฎบรรทัดเดียว (line 17), ไม่มีแถว human_verification, ไม่มีแถวที่ verdict เป็น FAIL/BLOCKED

## งานแต่ละชิ้น

| id | สถานะ | ช่องว่างที่เหลือ |
|---|---|---|
| staging-docker-daemon | fixed | ภาพ xpay:staging build ได้เฉพาะผ่าน temp Dockerfile นอก repo (/tmp/xpay-staging-build/) — ที่ HEAD มี 2 build defect ที่ควรแก้ในงาน build ต่างหาก: (1) go.mod:3 ต้องการ go 1.27.5 แต่ Dockerfile:10,26 p |
| staging-rebuild-i18n | fixed | 18081 (URL มาตรฐานใน docs/UAT-ENV.md) ยังชี้ host process `paymux` PID 36558 ไม่ใช่ container staging — container อยู่ที่ 18082 (XPAY_STAGING_PORT ใน deploy/staging.env, gitignored) เรื่องเดิมก่อนงานน |
| coverage-frontend-rerun | blocked | เกณฑ์ยอมรับ exit 0 + threshold 100% ทั้ง 4 ตัวยังไม่ผ่าน — ต้องตัดสินใจของเจ้าของ: เพิ่มเทสต์ครอบคลุมไฟล์ที่ขาด (main.tsx ทั้งสอง, card/separator/textarea, dropdown-menu, runtime, render) หรือทบทวน ta |
| webhook-retry-wiring | fixed | ยังไม่ได้รันพฤติกรรม retry บน instance staging จริง (binary staging เป็น build เดิม ไม่ได้ rebuild/restart — นอกขอบเขตงานนี้); แถว 10.3 ระบุไว้ใน cell ว่ารันด้วย go test บน sqlite จริง; test ขา postgr |
| checklist-exit-evidence | fixed | log ต้นฉบับแบบ transcript ของรอบ Phase 8/9 (2026-12-12/13) ไม่มีแล้ว — เขียนตรง ๆ ในโน้ต §วิธีใช้ตาราง; 42 แถวจึงอ้าง exit จากตาราง 08/09-VERIFICATION + artifacts /tmp (tmpfs อาจหาย); ผลข้างเคียงบน st |
| uat-env-internal-port | fixed | — |
| staging-base-url-checkout | fixed | deploy/staging.env ไม่ได้แก้ตามชื่อไฟล์ที่คาด: instance ที่ checkout_url ชี้ https://10.252.1.8:18080 คือ hub บน 18081 (launchd job `local.xpay.thai-uat.backend`, key = `PAYMUX_BASE_URL`) ไม่ใช่ตัว co |
| staging-outbound-ssrf | accepted | เกณฑ์ของ (ก) — webhook_deliveries status=delivered + receiver HMAC บน 18081 — ไม่ได้รัน เพราะเลือก (ข) ตามที่โจทย์อนุญาต; ถ้าเจ้าของยืนยันเปิด flag ต้องตัดสินใจเพิ่มว่าเปิด instance ไหน: PAYMUX_ALLOW_ |
| awkward-2-rows | fixed | docs/UAT-CHECKLIST.md:91 (แถว 5.4) — ย่อยอ้าง "POST settings → 303" และ "reset → 303": ไม่พบ artifact ที่ capture exit/HTTP code ของ POST settings และ POST settings/{key}/reset (ค้น /tmp/awkward2, she |
| staging-docs-base-url | accepted | XPAY_DOCS_BASE_URL ยังไม่ถูกตั้งใน deploy/staging.env — คงไว้ตาม gap 6 (MILESTONES.md:38) / 11-VERIFICATION G2 จนกว่าเจ้าของจะ deploy home site สำหรับ staging และตัดสินใจ origin เอง; เกณฑ์ "ลิงก์ 4 หน |

## เหตุผลคำตัดสิน

- workItem coverage-frontend-rerun ยังสถานะ blocked ไม่ใช่ fixed/accepted — เกณฑ์ ready กำหนดว่าทุก workItem ต้อง fixed/accepted และไม่มี blocked; เนื้อหายอมรับว่า exit 1 และ threshold ทั้ง 4 ตัวไม่ผ่าน (100% ทั้ง home/src และ dashboard/src), MILESTONES.md:34 gap 2 กับ 11-VERIFICATION.md:59-62 (G1) ยังเปิดอยู่
- งาน open 3 รายการจากผลสำรวจตอนต้นไม่มี workItem ใด cover: (1) uat-guide-html-pdf-untracked — git status ยังขึ้น ?? docs/UAT-GUIDE.html และ ?? docs/UAT-GUIDE.pdf; (2) nyquist-validation-missing — find .planning/phases -name '*VALIDATION*' ยังได้ 0 ไฟล์; (3) api-status-after-full-refund — ยังบันทึกใน v1.1-SUMMARY ว่า behavior หลัง refund เต็มยังไม่ตัดสินว่าถูกหรือผผิด
- เกณฑ์ข้ออื่นผ่าน: checklist debt = 0 (นับจริงดังคำอธิบาย), staging ตอบ (healthz/readyz HTTP 200 exit 0 บน 127.0.0.1:18081), workItem fixed/accepted ตัวอื่น 8 ตัว spot-check ตรงตามที่อ้าง — แต่เพราะยังมี blocked 1 ตัว + open ไม่ถูก cover 3 รายการ จึงยังไม่ใช่ 100%

## Gate รอบสุดท้าย

- git log bb624d0588af8e8e1a928f7f4511a3b6d8d30750..HEAD trailer (รอบสุดท้าย) → count 0
- go test ./docs/ -count=1 → exit 0
- bun scripts/check-docs.ts → exit 0
- bun scripts/check-ui-doc-links.ts → exit 0
- bun run --cwd frontend typecheck → exit 1
- bun run --cwd frontend test:frontend → exit 0
- bun run --cwd frontend coverage:frontend → exit 0
- go build ./... → exit 0
- make test → exit 2 (pre-existing: เป็นของเดิม (pre-existing) ไม่ได้เกิดจากงานรอบนี้ — หลักฐาน: (1) FAIL คือ TestContextPolicy ที่ internal/memorycheck/memorycheck_test.go:451 ซึ่ง stat ไฟล์ใน .memory/context-policy.yaml task_classes.research/qa.mandatory_load (บรรทัด 63, 112) แล้วพบว่า .planning/REQUIREMENTS.md ไม่มีอยู่จริง (ls: No)
- curl staging healthz → exit 0 {"status":"ok"}


## หลักฐานคำตัดสิน (จากผู้ตรวจความพร้อม)

- awk นับแถว PASS ที่ไม่มี exit ในช่องหลักฐาน → total_with_PASS=78 literal_exit=78 no_exit=0 (คำสั่ง: awk -F'|' บน docs/UAT-CHECKLIST.md ตรวจ ev ~ /PASS/ กับรูปแบบ exit[ =:]?[0-9]/EXIT=) — เปลี่ยนจากหนี้ 65/78 เหลือ 0 หลังงาน checklist-exit-evidence
- grep -n 'ยังไม่รัน' docs/UAT-CHECKLIST.md → เจอเฉพาะบรรทัด 17 ซึ่งเป็นบรรทัดกฎ ("ไม่มีหลักฐาน → เขียน...") — ไม่มีแถวตรวจสอบค้าง; grep -c human_verification → 0
- awk จำแนก prefix ช่องหลักฐาน → ไม่มีแถว FAIL/BLOCKED; แถว non-PASS มี 11 แถว = นโยบาย 6.1 (owner-accepted 2026-12-14) + SKIPPED live 9 แถว (2.2-2.10, tests exit 0 + เหตุผลไม่มี credentials) + NOT_CONFIGURED 7.1 (ตาม REQ) + §12 agent-run (owner decision)
- curl http://127.0.0.1:18081/healthz → {"status":"ok"} HTTP=200 curl_exit=0; curl http://127.0.0.1:18081/readyz → {"status":"ready"} HTTP=200 curl_exit=0 (รันเองรอบนี้ผ่าน mcp ctx_execute)
- spot-check checklist-exit-evidence: ls -la .re/round2/logs/uat-checklist-exit-fill-20261214.log → 35898 B มีจริง; grep -c 'exit=' ไฟล์นั้น → 171
- spot-check uat-env-internal-port: docs/UAT-ENV.md:17 ระบุ Internal = 127.0.0.1:19101 พร้อมหมายเหตุวัดจาก lsof (บรรทัด 24, 37-40) — ตรงกับที่งานอ้าง
- spot-check webhook-retry-wiring: grep -c RetrySchedule pkg/hub/xpay.go → 2; go test ./pkg/hub/ -run TestWebhookRetryScheduleWiredFromSetting -count=1 → ok github.com/xpopit/xpay/pkg/hub 1.025s, test_exit=0 (รันเองรอบนี้)
- spot-check awkward-2-rows: docs/UAT-CHECKLIST.md:91 แถว 5.4 เป็น PASS (5 จาก 5) มี exit ทุกจุด (Pending→succeed + Late success) และ ls /tmp/awkward2/ มี case-pending-succeed.log + case-late-success.out (mtime 2026-12-14)
- งาน blocked: ผลสำรวจของ ask ระบุ coverage-frontend-rerun status="blocked" (exit 1, threshold ทั้ง 4 ไม่ผ่าน); ยืนยันจาก .planning/MILESTONES.md:34 (gap 2 ยัง open) และ .planning/phases/11-ui-help/11-VERIFICATION.md:59-62 (G1 'ต้อง re-run เมื่อเครื่องว่าง')
- งาน open ไม่ถูก cover 1: git status --porcelain docs/UAT-GUIDE.html docs/UAT-GUIDE.pdf → ?? ทั้งสองไฟล์ (ยัง untracked)
- งาน open ไม่ถูก cover 2: find .planning/phases -name '*VALIDATION*' | wc -l → 0
- งาน open ไม่ถูก cover 3: .planning/milestones/v1.1-SUMMARY.md ยังบันทึกเรื่อง api-status หลัง refund เต็มว่ายังไม่ตัดสิน (จากผลสำรวจตอนต้นของ ask — ไม่พบ workItem ในรายการงานที่ทำไปที่ cover รายการนี้)
