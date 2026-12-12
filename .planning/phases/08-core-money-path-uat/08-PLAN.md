---
phase: 08-core-money-path-uat
plan: 01
type: execute
wave: 1
depends_on:
  - 07-uat-framework-staging
files_modified:
  - docs/UAT-CHECKLIST.md
  - .planning/phases/08-core-money-path-uat/08-VERIFICATION.md
autonomous: true
requirements:
  - UAT-02
  - UAT-03
  - UAT-04
  - UAT-05
  - UAT-06
must_haves:
  truths:
    - " money path รันจริงบน UAT URL: สร้าง payment → เปิด checkout → simulator succeed → ยืนยันสถานะด้วย GET /v1/payments/{id} เท่านั้น (ห้ามยืนยันจาก return URL)"
    - "refund รันจริง: ยอด refund สะท้อนบน payment และมีหลักฐาน ledger"
    - "console walkthrough รันจริงผ่านหน้า dashboard (first-run setup, sign-in, providers, payments, apps, settings) โดยไม่มี error"
    - "webhook outbound signed delivery ที่ receiver example ตรวจลายเซ็นผ่าน + inbound provider webhook ผ่านเข้า hub"
    - "ทุกแถวของ docs/UAT-CHECKLIST.md พื้นที่ 1-10 ถูกแทนคอลัมน์ 'ยังไม่รัน (Phase 8)' ด้วยผลจริง (command+exit+output) หรือ BLOCKED/FAIL/ไม่มีหลักฐาน/human_verification ตรง ๆ ไม่มี PASS โดยไม่มีหลักฐาน"
    - "UAT-06 (merchant เดโมด้วยคู่มือไทยคนเดียว ไม่มี agent ช่วย) บันทึกเป็น human_verification พร้อมเหตุผล ไม่แกล้งทำว่าผ่าน"
  artifacts:
    - path: "docs/UAT-CHECKLIST.md"
      provides: "checklist sections 1-10 evidence column filled with real results (UAT-02..05)"
      contains: "หลักฐาน/สถานะ"
    - path: ".planning/phases/08-core-money-path-uat/08-VERIFICATION.md"
      provides: "phase verification: 5 success criteria -> real results, REQ closure, commands+exits"
      contains: "Success Criteria"
  key_links:
    - from: "docs/UAT-CHECKLIST.md"
      to: "docs/UAT-ENV.md"
      via: "environment pointer (staging URL / local demo methods)"
      pattern: "UAT-ENV\\.md"
    - from: ".planning/phases/08-core-money-path-uat/08-VERIFICATION.md"
      to: "docs/UAT-CHECKLIST.md"
      via: "evidence cells referenced per success criterion"
      pattern: "UAT-CHECKLIST\\.md"
---

<objective>
รัน UAT checklist จริงบน UAT environment (test mode + connector Simulator เท่านั้น) ปิด Phase 8:
UAT-02 (money path), UAT-03 (refund), UAT-04 (console walkthrough), UAT-05 (webhooks out+in),
UAT-06 (Thai-guide demo — human verification) และเติมคอลัมน์ "หลักฐาน/สถานะ" ใน
docs/UAT-CHECKLIST.md ทุกแถวพื้นที่ 1-10 ด้วยผลรันจริง (command + exit + output) หรือ
BLOCKED/FAIL/ไม่มีหลักฐาน/human_verification ตรง ๆ

Purpose: พิสูจน์ว่า core money path ใช้งานได้จริงตามเกณฑ์สำเร็จ 5 ข้อของ ROADMAP Phase 8
Output: docs/UAT-CHECKLIST.md ฉบับรันจริง + 08-VERIFICATION.md
</objective>

<execution_context>
@$HOME/.claude/get-shit-done/workflows/plan-phase.md
</execution_context>

<context>
@.planning/STATE.md
@.planning/ROADMAP.md
@.planning/REQUIREMENTS.md
@.planning/phases/07-uat-framework-staging/07-CONTEXT.md
@.planning/phases/07-uat-framework-staging/07-VERIFICATION.md
@docs/UAT-ENV.md
@docs/UAT-CHECKLIST.md
@docs/UAT-GATE-RUNS.md
@docs/UAT-GUIDE.md
@AGENTS.md

<interfaces>
<!-- สภาพแวดล้อมจริงที่สืบไว้ก่อนรัน (read-only) -->
UAT URL = http://127.0.0.1:18081 — healthz/readyz exit 0 (ตอบโดย host process
`paymux serve` PID 36558 จาก /Users/xpop/.local/share/xpay-thai-uat — **ไม่ใช่** container
ของ compose project `xpay-staging`; `docker compose ... ps` ว่างเปล่า, ไม่มี container ฟัง 18081)
สถานะ hub ที่ URL: first-run (root 303 → /setup, ไม่มี user ยัง) — เหมาะกับ walkthrough
setup จริง; setup_code อ่านจาก server.log ของ process นั้น (ห้ามลงเอกสาร)

methods ที่ docs/UAT-ENV.md อนุญาต: (1) staging URL ด้านบน (2) local demo §2 (hub + simulator
+ payment-tester ตาม quickstart) — ห้ามดัดแปลงสคริปต์/โค้ด, ห้ามแตะ production/provider จริง

ข้อห้ามไฟล์: pkg/hub/looseperms_test.go, paymux-thai/**, xpay-platform/**,
.planning/STATE.md, .planning/ROADMAP.md (gsd-plan-phase ขั้น 13b/13c สั่งแก้ 2 ไฟล์หลัง → ข้าม
และบันทึกว่า orchestrator ต้องทำเอง)
</interfaces>
</context>

<tasks>

<task type="auto">
  <name>Task 1: เติมหลักฐานพื้นที่ 1-2 (Setup/first-run, API /v1) จากรันจริง</name>
  <files>docs/UAT-CHECKLIST.md</files>
  <read_first>
    - docs/UAT-CHECKLIST.md (ไฟล์ที่กำลังแก้ — หัวข้อ เงื่อนไข และพื้นที่ 1-2)
    - docs/UAT-ENV.md §1-2 (URL มาตรฐาน + วิธีที่อนุญาต)
    - docs/quickstart.md §3-§7 (ลำดับ setup → simulator → payment)
    - server.log ของ UAT hub (setup_code — runtime เท่านั้น ห้ามคัดลอกลงเอกสาร)
  </read_first>
  <action>
รัน first-run setup บน http://127.0.0.1:18081 (POST /setup ด้วย token จาก log + email/password
ที่สร้างใหม่เก็บไว้ /tmp เท่านั้น) → sign-in → สร้าง app + API key → เพิ่ม provider Simulator
(test mode) ผ่านหน้า dashboard หรือ API ตามที่ hub รองรับ แล้วเรียก GET /v1/payments,
POST /v1/payments + Idempotency-Key (ซ้ำ key เดิม), เรียกโดยไม่มี scope → บันทึก
command + exit + output ลงคอลัมน์ "หลักฐาน/สถานะ" ของแถวพื้นที่ 1 (5 แถว) และ 2 (4 แถว)
แทนข้อความ `ยังไม่รัน (Phase 8)` — แถวไหนรันไม่ได้ให้เขียน BLOCKED/FAIL/ไม่มีหลักฐาน + เหตุผล
  </action>
  <acceptance_criteria>
    - `grep -Fc 'ยังไม่รัน (Phase 8)' docs/UAT-CHECKLIST.md` ลดลงเท่ากับจำนวนแถวพื้นที่ 1-2 ที่เต็ม (9)
    - ทุกแถวที่เขียน PASS มีคำสั่งจริง + exit + output จริงในช่องเดียวกัน
    - ไม่มีค่า secret (pmx_*/whsec_*/setup_code/master key/postgres URL) หลงเหลือในไฟล์
    - แถว money path ขั้นถัดไป (พื้นที่ 4-5) ยังไม่ถูกแตะใน task นี้
  </acceptance_criteria>
  <verify>
    <automated>grep -Fc 'ยังไม่รัน (Phase 8)' docs/UAT-CHECKLIST.md</automated>
  </verify>
  <done>พื้นที่ 1-2 มีหลักฐานรันจริงทุกแถว</done>
</task>

<task type="auto">
  <name>Task 2: money path + simulator (UAT-02) — ยืนยันผ่าน GET /v1/payments/{id} เท่านั้น</name>
  <files>docs/UAT-CHECKLIST.md</files>
  <read_first>
    - docs/UAT-CHECKLIST.md พื้นที่ 4 (Pay page) และ 5 (Checkout simulator)
    - docs/quickstart.md §7-§9 (ลำดับจ่าย + awkward cases)
    - docs/payments.md §End-to-end lifecycle, §Hosted checkout and links
  </read_first>
  <action>
เปิด checkout_url ของ payment ที่สร้าง → กด Succeed บนหน้า simulator (browser หรือ HTTP
ตามที่หน้ารองรับ) → ยืนยันสถานะด้วย `GET /v1/payments/{id}` เท่านั้น (ห้ามอ้าง return URL)
→ ทดลอง Decline/Fail และเคส awkward อย่างน้อย 1 แถวตามตาราง quickstart §9 → บันทึก
command + exit + output ลงคอลัมน์หลักฐานของพื้นที่ 4 (4 แถว) และ 5 (4 แถว)
  </action>
  <acceptance_criteria>
    - มี output จริงของ `GET /v1/payments/{id}` ที่ status=succeeded หลังกด Succeed
    - อย่างน้อย 1 awkward case ถูกรันและบันทึกผลจริง
    - ทุกแถวพื้นที่ 4-5 ไม่เหลือ `ยังไม่รัน (Phase 8)`
    - ไม่มีการยืนยันสถานะจาก return URL เป็นหลักฐาน
  </acceptance_criteria>
  <verify>
    <automated>grep -Fc 'ยังไม่รัน (Phase 8)' docs/UAT-CHECKLIST.md</automated>
  </verify>
  <done>money path พิสูจน์ด้วย GET /v1/payments/{id} (UAT-02)</done>
</task>

<task type="auto">
  <name>Task 3: refund (UAT-03) — ยอดสะท้อนบน payment + หลักฐาน ledger</name>
  <files>docs/UAT-CHECKLIST.md</files>
  <read_first>
    - docs/UAT-CHECKLIST.md พื้นที่ 7 (Refunds)
    - docs/quickstart.md §8 (ตัวอย่าง POST /v1/payments/{id}/refunds)
    - docs/payments.md §Refund captured funds
  </read_first>
  <action>
สร้าง/ใช้ payment ที่ succeeded แล้วเรียก refund ยอดเต็ม + partial + เกินยอด + กับ payment
ที่ยังไม่ captured → ตรวจ payment amount/ledger ผ่าน GET /v1/payments/{id} และหน้า trace
ใน dashboard → บันทึก command + exit + output ลงคอลัมน์หลักฐานของพื้นที่ 7 (5 แถว)
  </action>
  <acceptance_criteria>
    - มี output จริงของคำสั่ง refund อย่างน้อย 2 กรณี (เต็ม/บางส่วน) + ผลตรวจ payment หลัง refund
    - แถว refund เกินยอด/ไม่ captured มีผลรันจริง (ผ่านหรือ FAIL ตามที่เป็น)
    - ทุกแถวพื้นที่ 7 ไม่เหลือ `ยังไม่รัน (Phase 8)`
  </acceptance_criteria>
  <verify>
    <automated>grep -Fc 'ยังไม่รัน (Phase 8)' docs/UAT-CHECKLIST.md</automated>
  </verify>
  <done>refund สะท้อนบน payment + ledger evidence (UAT-03)</done>
</task>

<task type="auto">
  <name>Task 4: webhooks outbound + inbound (UAT-05)</name>
  <files>docs/UAT-CHECKLIST.md</files>
  <read_first>
    - docs/UAT-CHECKLIST.md พื้นที่ 6 (Webhooks)
    - docs/webhooks.md §Register the endpoints, §Verify the exact bytes
    - examples/webhook-receiver/receiver.py (ตัวอย่างที่ตรวจลายเซ็นจริง)
    - docs/quickstart.md §5
  </read_first>
  <action>
รัน receiver example (examples/webhook-receiver/receiver.py หรือ webhook-receiver-go) บน
loopback → ลงทะเบียน endpoint ใน app → กระตุ้น event → ยืนยัน receiver ตรวจ signature ผ่าน
(Standard Webhooks) → ทดสอบ retry/replay ซ้ำ → ทดสอบ inbound: ตรวจ delivery ของ simulator
ที่เข้า POST /hooks/{provider_account_id} และส่ง signature ผิดเพื่อยืนยันว่าถูกปฏิเสธ →
บันทึก command + exit + output ลงคอลัมน์หลักฐานของพื้นที่ 6 (4 แถว)
หมายเหตุ: ถ้า hub บล็อก loopback webhook (ไม่มี XPAY_ALLOW_PRIVATE_WEBHOOKS) ให้บันทึก
BLOCKED + เหตุผล ห้ามแก้โค้ด/สคริปต์เพื่อให้ผ่าน
  </action>
  <acceptance_criteria>
    - มี output จริงของ receiver ที่ยืนยันลายเซ็น (ไม่ใช่ receiver ที่ skip verification)
    - มีผลตรวจ inbound อย่างน้อย 1 รายการ + bad-signature case
    - ทุกแถวพื้นที่ 6 ไม่เหลือ `ยังไม่รัน (Phase 8)`
    - ไม่มี whsec_* หลงเหลือในไฟล์
  </acceptance_criteria>
  <verify>
    <automated>grep -Fc 'ยังไม่รัน (Phase 8)' docs/UAT-CHECKLIST.md</automated>
  </verify>
  <done>outbound signed delivery + inbound provider webhook verified (UAT-05)</done>
</task>

<task type="auto">
  <name>Task 5: console walkthrough (UAT-04) — providers, payments, apps, settings</name>
  <files>docs/UAT-CHECKLIST.md</files>
  <read_first>
    - docs/UAT-CHECKLIST.md พื้นที่ 3 (Operator console), 8 (Apps), 9 (Providers), 10 (Settings)
    - docs/dashboard.md (Navigation and roles, Trace a payment, Settings and inheritance)
  </read_first>
  <action>
sign-in เข้า dashboard แล้วเปิดหน้า Navigation/roles, Payments (trace รายการที่ทำใน Task 2-3),
Apps and keys, Providers, Settings (เปลี่ยนค่าแล้วเปลี่ยนกลับ, ตรวจ default) — ตรวจว่าทุกหน้า
ใช้งานได้จริงไม่มี error → บันทึกผล (HTTP status / พฤติกรรมที่สังเกตได้) ลงคอลัมน์หลักฐาน
ของพื้นที่ 3 (4 แถว), 8 (5 แถว), 9 (5 แถว), 10 (5 แถว) — แถว capability matrix/routing rule
ที่ต้องตั้งค่าเฉพาะให้รันเท่าที่ทำได้ แล้วเขียน BLOCKED/FAIL + เหตุผลสำหรับที่เหลือ
  </action>
  <acceptance_criteria>
    - ทุกแถวพื้นที่ 3, 8, 9, 10 ไม่เหลือ `ยังไม่รัน (Phase 8)`
    - อย่างน้อยหนึ่งหน้า dashboard ถูกเปิดจริงและบันทึก HTTP result
    - แถวที่รันไม่ได้เขียน BLOCKED/FAIL/ไม่มีหลักฐาน + เหตุผล (ไม่ใช่ PASS)
  </acceptance_criteria>
  <verify>
    <automated>grep -Fc 'ยังไม่รัน (Phase 8)' docs/UAT-CHECKLIST.md</automated>
  </verify>
  <done>console walkthrough ผ่านทุก section โดยไม่มี error (UAT-04)</done>
</task>

<task type="auto">
  <name>Task 6: UAT-06 Thai-guide demo + สรุปผล (08-VERIFICATION.md)</name>
  <files>
    - docs/UAT-CHECKLIST.md
    - .planning/phases/08-core-money-path-uat/08-VERIFICATION.md
  </files>
  <read_first>
    - docs/UAT-GUIDE.md §สำหรับผู้ทดสอบ (เดโมฝาก–ถอน) และ §8 (วิธีเก็บหลักฐาน)
    - .planning/ROADMAP.md Phase 8 Success Criteria ทั้ง 5 ข้อ
    - .planning/REQUIREMENTS.md UAT-02..06
  </read_first>
  <action>
UAT-06 = merchant เดโมครบวงจรด้วยคู่มือไทยคนเดียวโดยไม่มี agent ช่วย — เงื่อนไขของ REQ นี้
กันไม่ให้ agent รันแทน ให้บันทึกเป็น human_verification พร้อมเหตุผลใน 08-VERIFICATION.md
(ไม่ใส่ PASS) → เขียน 08-VERIFICATION.md: เกณฑ์สำเร็จ 5 ข้อ → ผลจริง, REQ-IDs ที่ปิดได้/ปิดไม่ได้
พร้อมเหตุผล, คำสั่ง+exit ทุกอัน, งานค้าง (compose --build BLOCKED, govulncheck go1.27.4) →
ตรวจ `grep -Fc 'ยังไม่รัน (Phase 8)' docs/UAT-CHECKLIST.md` ต้องเหลือเฉพาะแถวตัวอย่าง/คำอธิบาย
  </action>
  <acceptance_criteria>
    - 08-VERIFICATION.md มีตาราง Success Criteria ครบ 5 ข้อพร้อม evidence
    - UAT-06 ถูกบันทึกเป็น human_verification ไม่ใช่ PASS
    - `grep -Fc 'ยังไม่รัน (Phase 8)' docs/UAT-CHECKLIST.md` เท่ากับจำนวนแถวที่ยังไม่ใช่แถวตรวจสอบจริง (ตัวอย่าง + คำอธิบาย)
    - ไม่มี trailer (Co-authored-by/Signed-off-by/Generated-by) ใน commit
  </acceptance_criteria>
  <verify>
    <automated>grep -Fc 'ยังไม่รัน (Phase 8)' docs/UAT-CHECKLIST.md; git log -1 --format=%B</automated>
  </verify>
  <done>08-VERIFICATION.md สรุปครบ + UAT-06 = human_verification</done>
</task>

</tasks>

<verification>
- `grep -Fc 'ยังไม่รัน (Phase 8)' docs/UAT-CHECKLIST.md` == 2 (แถวตัวอย่าง + คำอธิบายวิธีใช้ตาราง) หลังเติมครบทุกแถวพื้นที่ 1-10
- ทุกแถวที่เขียน PASS มี command + exit + output ในช่องเดียวกัน
- ไม่มี secret ในไฟล์ที่แก้: `grep -En 'pmx_(test|live)_(sk|pk)_[A-Za-z0-9]{8}|whsec_[A-Za-z0-9]{8}|XPAY_MASTER_KEY=[A-Za-z0-9+/]{40}'` บนไฟล์ที่แก้ → ไม่มีแมตช์
- ไม่มี `](http` outbound link ในไฟล์ที่แก้
- `git diff --name-only` แตะเฉพาะ docs/UAT-CHECKLIST.md + .planning/phases/08-* (ห้ามแตะไฟล์ต้องห้าม)
- commit ข้อความ `docs(08): ...` ไม่มี trailer, git add เป็นรายเส้นทาง
</verification>

---

*Phase: 08-core-money-path-uat · plan 01 (UAT-02..06)*
*Planned: 2026-12-12 via gsd-plan-phase skill (skill loaded; planner/checker sub-agents unavailable in this runtime → filesystem-fallback plan written here; steps 13b/13c STATE/ROADMAP edits skipped per task rules — orchestrator must do them)*
