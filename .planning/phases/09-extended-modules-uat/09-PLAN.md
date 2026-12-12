---
phase: 09-extended-modules-uat
plan: 01
type: execute
wave: 1
depends_on:
  - 08-core-money-path-uat
files_modified:
  - docs/UAT-CHECKLIST.md
  - .planning/phases/09-extended-modules-uat/09-VERIFICATION.md
autonomous: true
requirements:
  - UAT-07
  - UAT-08
  - UAT-09
  - UAT-10
must_haves:
  truths:
    - " SDK/examples รันจริงทุกตัว: Go SDK, JS SDK, examples/api-client, examples/payment-tester, webhook receivers (Go/JS/Python) — แต่ละตัวมีคำสั่งจริง + exit จริง + output จริง"
    - " connector ทุกตัวใน matrix มีแถวที่ผ่านหรือแถวที่ข้ามพร้อมเหตุผลชัดเจน; simulator ต้องผ่านเสมอ"
    - " subscriptions, disputes, invoices/credit notes, payouts: create → lifecycle event → evidence รันจริงบน test mode + Simulator"
    - " OIDC/MCP/audit/health-metrics: รันจริงถ้า configured; ถ้าไม่ config ทำเครื่องหมาย not-configured พร้อมเหตุผล — ห้ามปั้นผล"
    - " แถว pointer ทั้ง 9 แถวใน docs/UAT-CHECKLIST.md section 11 ถูกแทน 'ยังไม่รัน (Phase 9)' ด้วยผลจริง + เพิ่มแถว health/metrics ตามที่จำเป็น"
    - " ห้ามเขียน secret (pmx_*, whsec_*, setup_code, master key, postgres URL, TOTP secret) ลงเอกสารใด ๆ — เก็บไว้ /tmp เท่านั้น"
  artifacts:
    - path: "docs/UAT-CHECKLIST.md"
      provides: "section 11 rows filled with real Phase 9 results (UAT-07..10)"
      contains: "หลักฐาน/สถานะ"
    - path: ".planning/phases/09-extended-modules-uat/09-VERIFICATION.md"
      provides: "phase verification: 4 success criteria -> real results, REQ closure, commands+exits"
      contains: "Success Criteria"
  key_links:
    - from: "docs/UAT-CHECKLIST.md"
      to: "docs/UAT-ENV.md"
      via: "environment pointer (staging URL / local demo methods)"
      pattern: "UAT-ENV\\.md"
    - from: ".planning/phases/09-extended-modules-uat/09-VERIFICATION.md"
      to: "docs/UAT-CHECKLIST.md"
      via: "evidence cells referenced per success criterion"
      pattern: "UAT-CHECKLIST\\.md"
---

<objective>
รัน UAT จริงบน UAT environment (test mode + connector Simulator เท่านั้น) ปิด Phase 9:
UAT-07 (SDK/examples), UAT-08 (connectors ทุกตัว), UAT-09 (subscriptions, disputes,
invoices/credit notes, payouts), UAT-10 (OIDC, MCP, audit/logs, health/metrics) และ
แทนคอลัมน์ "ยังไม่รัน (Phase 9)" ใน docs/UAT-CHECKLIST.md section 11 (9 แถว) ด้วยผลรันจริง
(command + exit + output) หรือ not-configured/skipped + เหตุผลตรง ๆ

Purpose: พิสูจน์ extended modules ตามเกณฑ์สำเร็จ 4 ข้อของ ROADMAP Phase 9
Output: docs/UAT-CHECKLIST.md ฉบับรันจริง + 09-VERIFICATION.md
</objective>

<execution_context>
@$HOME/.claude/get-shit-done/workflows/plan-phase.md
</execution_context>

<context>
@.planning/ROADMAP.md
@.planning/REQUIREMENTS.md
@docs/UAT-ENV.md
@docs/UAT-CHECKLIST.md
@docs/UAT-GATE-RUNS.md
@.planning/phases/08-core-money-path-uat/08-VERIFICATION.md
@AGENTS.md

<interfaces>
<!-- GSD entry — บันทึกสถานะการเรียก -->
Skill "gsd-plan-phase" เรียกได้ (โหลด objective/process ครบ) แต่ orchestrator ของสกิล
ต้องใช้ AskUserQuestion + spawn gsd-planner/gsd-plan-checker ซึ่ง subagent รันแบบ
interactive ไม่ได้ → ทำ filesystem-fallback plan ไฟล์นี้เองจาก ROADMAP Track C
Phase 9 (เกณฑ์ 4 ข้อ) + REQUIREMENTS UAT-07..10 (เหมือนที่ Phase 8 บันทึกไว้)
ห้ามแก้ .planning/STATE.md / .planning/ROADMAP.md (เป็นหน้าที่ orchestrator)

<!-- สภาพแวดล้อมจริงที่สืบไว้ก่อนรัน (read-only, วันนี้) -->
UAT URL = http://127.0.0.1:18081 — healthz ตอบ {"status":"ok"} exit 0; ผู้ให้บริการคือ
host process `paymux serve` PID 36558 (/Users/xpop/.local/share/xpay-thai-uat) ฟัง 18081
และ internal 19101 (lsof — ต่างจากตัวเลข 19100 ในตาราง UAT-ENV ซึ่งชี้อีก instance;
ต้องวัดและบันทึกตามจริงระหว่างรัน)
Session ที่ Phase 8 ทิ้งไว้ยังใช้ได้: GET /dashboard/overview ด้วย /tmp/p8-cookies.txt
→ 200 "uat-phase8-admin@example.com (admin)"; ถ้าหมดอายุให้ login ใหม่ด้วย
email/password จาก /tmp/p8-creds.env + TOTP secret ที่ /tmp/p8-setup-post.html
(ห้ามคัดลอกค่าเหล่านี้ลงเอกสาร)
Local demo: มี ./bin/xpay (PID 95988) ฟัง 18080 + internal 19100 อยู่ก่อนแล้ว — ต้อง
ตรวจสอบสถานะ (health/setup/ข้อมูล) ก่อนใช้ หรือรัน instance ใหม่ตาม UAT-ENV §2
บนพอร์ตที่ว่าง (8080 ถูก xerp-serv ยึด)
payment-tester: worktree /Volumes/M2_1TB/xdev/xPay-payment-tester (examples/payment-tester)
มี uat/run.sh รัน scenario ครบชุดกับ hub ทิ้งได้เอง (exit 0 = ทุก scenario ผ่าน)

methods ที่ docs/UAT-ENV.md อนุญาต: (1) staging URL (2) local demo §2 — ห้ามดัดแปลง
สคริปต์/โค้ดเพื่อให้ gate ผ่าน, ห้ามแตะ production/provider จริง

ข้อห้ามไฟล์: pkg/hub/looseperms_test.go, paymux-thai/**, xpay-platform/**,
.planning/STATE.md, .planning/ROADMAP.md
</interfaces>
</context>

<tasks>

<task type="auto">
  <name>Task 1: SDK/examples ทุกตัวรันจริง (UAT-07)</name>
  <files>docs/UAT-CHECKLIST.md</files>
  <read_first>
    - docs/UAT-CHECKLIST.md section 11 แถว 1 (pointer SDK/examples)
    - scripts/ci.sh s_examples/s_sdk/s_js_sdk (คำสั่ง CI มาตรฐานของแต่ละตัว)
    - examples/api-client/main.go (env: XPAY_URL, XPAY_API_KEY, XPAY_IDEMPOTENCY_KEY)
    - /Volumes/M2_1TB/xdev/xPay-payment-tester/examples/payment-tester/README.md + uat/run.sh
    - examples/webhook-receiver/receiver.py, examples/webhook-receiver-go/main.go,
      examples/webhook-receiver-js/receiver.mjs (แต่ละตัวรัน server ได้ด้วย XPAY_WEBHOOK_SECRET)
  </read_first>
  <action>
รันทุกตัวด้วยคำสั่งจริง บันทึก command + exit + output:
(1) Go SDK: cd sdk/go && go vet ./... && go test -race ./...
(2) JS SDK: bun install --cwd sdk/js --frozen-lockfile && bun run --cwd sdk/js typecheck
    && bun run --cwd sdk/js test && bun run --cwd sdk/js build
(3) api-client: go test ./examples/api-client/... แล้วรัน main จริงกับ hub
    (XPAY_URL + XPAY_API_KEY จาก /tmp/p8-creds.env, idempotency key ใหม่) → "Created payment:"
(4) payment-tester: bash uat/run.sh ใน worktree (หรือ go run . แล้วเรียก HTTP ของ :9090)
    — ถ้าใช้ uat/run.sh ให้รายงานผล scenario ทุกแถว + exit
(5) webhook receivers ทั้ง 3: รัน test suite ของแต่ละตัว
    (python3 -m unittest discover -s examples/webhook-receiver -p 'test_*.py';
     node --test examples/webhook-receiver-js/receiver.test.mjs;
     go test ./examples/webhook-receiver-go/...)
    + รัน server จริงของแต่ละตัว (Python/Go/JS) รับ signed event 1 ฉบับจาก hub
    (local demo ที่อนุญาต private webhook) แล้วตรวจ inbox — ถ้าตัวไหนรัน live ไม่ได้
    ให้เขียนเหตุผลตรง ๆ
เติมผลรวมลงแถว section 11.1 (split เป็นตารางรายตัวถ้าจำเป็น) แทน "ยังไม่รัน (Phase 9)"
  </action>
  <acceptance_criteria>
    - ทุกตัว (5 กลุ่ม) มีคำสั่งจริง + exit จริง + output สรุปจริงใน checklist
    - ไม่มี secret หลงเหลือใน docs/UAT-CHECKLIST.md
    - แถวเดิม "ยังไม่รัน (Phase 9)" ของขั้น SDK/examples หายไป
  </acceptance_criteria>
  <verify>
    <automated>grep -c 'ยังไม่รัน (Phase 9)' docs/UAT-CHECKLIST.md</automated>
  </verify>
  <done>UAT-07 มีหลักฐานรันจริงทุกตัว</done>
</task>

<task type="auto">
  <name>Task 2: connectors ทุกตัว (UAT-08)</name>
  <files>docs/UAT-CHECKLIST.md</files>
  <read_first>
    - docs/UAT-CHECKLIST.md section 11 แถว 2
    - scripts/capmatrix output (connector × capability)
    - docs/connectors.md §2, §8 (capability + conformance kit)
    - internal/config หรือ env ของ staging (มี sandbox creds ไหม — ตรวจแบบไม่เปิดค่า)
  </read_first>
  <action>
ทำตารางราย connector (cashfree, paddle, payu, razorpay, remote, simulator, stripe, whop, zoho):
- simulator: รัน live บน UAT (สร้าง payment → succeed → refund/dispute/payout อย่างน้อย
  1 รายการต่อ lifecycle ที่ Task 3-6 ใช้) → ต้อง PASS เสมอ
- แถวอื่น: ตรวจว่ามี sandbox/test account ค้างไว้ใน staging ไหม (GET /dashboard/providers)
  ถ้าไม่มี → เขียน SKIPPED + เหตุผลชัดเจน (ไม่มี sandbox credentials ใน environment นี้;
  รอบ UAT นี้เป็น test mode + Simulator เท่านั้นตาม docs/UAT-ENV.md)
- สนับสนุน: go test ./connectors/... (conformance/unit ของ connector แต่ละตัว) บันทึก exit
  — ถ้ามีตัวที่ล้ม บันทึกตามจริงห้ามปกปิด
- remote connector: รัน examples/remote-connector (test mode) ถ้าทำได้ในเวลาที่กำหนด
เติมผลรวม + เหตุผลแถวข้ามลง section 11.2 (ตารางราย connector)
  </action>
  <acceptance_criteria>
    - simulator row = PASS พร้อมหลักฐาน live
    - ทุก connector มีแถว (ผ่าน หรือ ข้าม + เหตุผล) ครบทุกตัวใน matrix
    - go test ./connectors/... มี exit จริงบันทึก (ไม่ว่าจะ 0 หรือไม่)
  </acceptance_criteria>
  <verify>
    <automated>grep -c 'ยังไม่รัน (Phase 9)' docs/UAT-CHECKLIST.md</automated>
  </verify>
  <done>UAT-08 มีแถวครบทุก connector พร้อมเหตุผล</done>
</task>

<task type="auto">
  <name>Task 3: subscriptions + disputes + invoices/credit notes + payouts (UAT-09)</name>
  <files>docs/UAT-CHECKLIST.md</files>
  <read_first>
    - docs/billing.md (create/activate, GST invoice setup, payout separate)
    - docs/UAT-CHECKLIST.md section 11 แถว 3-6
    - internal/httpapi/httpapi.go RouteScopes (POST /v1/subscriptions, /v1/payouts)
    - internal/dashboard/disputes.go + pages.go:133 (simulate-dispute, accept, evidence,
      credit-note routes), subscriptions.go:77 (simulate-renewal)
    - internal/dashboard/tax.go (tax-entities, apps/{id}/tax)
  </read_first>
  <action>
รัน create → lifecycle event → evidence บน staging (fallback local demo ถ้าจำเป็น พร้อมเหตุผล):
(1) Subscriptions: POST /v1/subscriptions (routing → simulator) → checkout /s/{id} →
    authorize ผ่าน simulator → GET /v1/subscriptions/{id} status=active; simulate-renewal
    (POST /dashboard/subscriptions/{id}/simulate-renewal) → มี invoice/payment ใหม่; cancel →
    lifecycle ปิด; บันทึก events ที่เห็น
(2) Disputes: สร้าง payment → simulator succeed (captured) → POST
    /dashboard/payments/{id}/simulate-dispute → dispute.created เข้า → หน้า
    /dashboard/disputes → respond (accept หรือ evidence) → status เปลี่ยน →
    credit note ผ่าน POST /dashboard/disputes/{id}/credit-note (ถ้าเคสนั้นมี)
(3) Invoices/credit notes: เปิด invoice issuance (tax entity + app tax profile) →
    payment สำเร็จ → GET /v1/invoices + /v1/invoices/{id} + /pdf → credit note จาก
    dispute/refund → GET /v1/credit_notes (+ /pdf) — ถ้าตั้ง tax ไม่ได้ในรอบนี้
    ให้บันทึก BLOCKED + เหตุผล ห้ามปั้น
(4) Payouts: POST /v1/payouts (simulator CapPayout, beneficiary ที่ validate ผ่าน) →
    status pending → paid/processing → GET /v1/payouts/{id} + list; บันทึก event/สถานะ
เติมผลรวมลง section 11.3-11.6
  </action>
  <acceptance_criteria>
    - ทั้ง 4 พื้นที่มี create → lifecycle → evidence (command+exit+output) หรือ BLOCKED+เหตุผล
    - ไม่มีการเรียก provider จริง — ทุกอย่างผ่าน simulator/test mode
    - ไม่มี secret ใน checklist
  </acceptance_criteria>
  <verify>
    <automated>grep -c 'ยังไม่รัน (Phase 9)' docs/UAT-CHECKLIST.md</automated>
  </verify>
  <done>UAT-09 มีหลักฐานครบทั้ง 4 พื้นที่</done>
</task>

<task type="auto">
  <name>Task 4: OIDC, MCP, audit/logs, health/metrics (UAT-10)</name>
  <files>docs/UAT-CHECKLIST.md</files>
  <read_first>
    - docs/UAT-CHECKLIST.md section 11 แถว 7-9 (+ แถว health/metrics ที่จะเพิ่ม)
    - docs/mcp.md (connect flow), internal/config/config.go loadOIDC (XPAY_OIDC_*)
    - internal/dashboard/sso.go ssoEnabled (d.o.OIDC != nil), pkg/hub/xpay.go:554-561
      (POST /mcp + well-known), internal/dashboard/audit_overview.go, logs.go
    - docs/UAT-ENV.md §1 (internal metrics port)
  </read_first>
  <action>
(1) OIDC: ตรวจว่า configured บน staging ไหม (presence-only: นับ key XPAY_OIDC_* ใน env ของ
    process แบบไม่เปิดค่า + GET /dashboard/login ดูว่ามีปุ่ม SSO ไหม) → ถ้าไม่:
    บันทึก not-configured + เหตุผล (staging ไม่ได้ตั้ง XPAY_OIDC_ISSUER/CLIENT_ID/SECRET);
    ถ้ามีให้รัน sign-in flow จริง
(2) MCP: รัน endpoint จริง — GET /.well-known/oauth-protected-resource/mcp (discovery) +
    POST /mcp unauthenticated (คาด 401) + ถ้าทำ OAuth client ได้ในเวลาที่กำหนดให้รัน
    tools/list → ถ้า flow ยาวเกินไป บันทึก partial พร้อมคำสั่งที่รันได้จริง +
    go test ./internal/dashboard/ -run MCP (ถ้ารัน)
(3) audit/logs: GET /dashboard/audit + GET /dashboard/logs + /dashboard/logs.jsonl
    ด้วย session → 200 + มีแถวจริง (audit record จากกิจกรรม Phase 8/9)
(4) health/metrics: curl healthz + readyz บน 18081; curl /metrics บน internal port ที่
    process staging ฟังจริง (วัดด้วย lsof — อย่าเชื่อตัวเลขในตาราง)
เติมผลรวมลง section 11.7-11.9 + เพิ่มแถว health/metrics ถ้ายังไม่มี
  </action>
  <acceptance_criteria>
    - ทุกแถวมีผลจริง หรือ not-configured + เหตุผล (ไม่เขียน PASS ไม่มีหลักฐาน)
    - OIDC ถ้าไม่ config → ทำเครื่องหมาย not-configured ชัดเจน
    - ไม่มี secret ใน checklist
  </acceptance_criteria>
  <verify>
    <automated>grep -c 'ยังไม่รัน (Phase 9)' docs/UAT-CHECKLIST.md</automated>
  </verify>
  <done>UAT-10 มีผลจริง/เหตุผลครบทุกแถว</done>
</task>

<task type="auto">
  <name>Task 5: เขียน 09-VERIFICATION.md + ตรวจ anti-patterns</name>
  <files>.planning/phases/09-extended-modules-uat/09-VERIFICATION.md</files>
  <read_first>
    - .planning/phases/08-core-money-path-uat/08-VERIFICATION.md (โครงที่ต้อง follow)
    - docs/UAT-CHECKLIST.md ฉบับที่เพิ่งแก้ (ผลรวมทุกแถว)
  </read_first>
  <action>
เขียน verification report: frontmatter + สภาพแวดล้อมที่รันจริง + Success Criteria 4 ข้อ
ของ ROADMAP (เกณฑ์ 1 SDK/examples, 2 connectors, 3 billing modules, 4 OIDC/MCP/audit)
→ ผลจริงต่อข้อ + Requirement IDs UAT-07..10 (ปิด/ไม่ปิดพร้อมเหตุผล) + ตารางคำสั่งหลัก
+ exit ทุกอัน + ข้อสังเกต/งานค้าง + Anti-pattern check (ไม่มี secret, ไม่มี trailer,
ไม่แตะไฟล์ต้องห้าม — ตรวจด้วย grep/git diff จริง) + Gaps Summary
  </action>
  <acceptance_criteria>
    - 4 success criteria มีผล + หลักฐานอ้างอิงแถว checklist
    - UAT-07..10 สถานะชัดเจน (CLOSED / NOT CLOSED + เหตุผล) — ปิดได้เฉพาะที่มีหลักฐาน
    - ทุกคำสั่งในตารางมี exit จริงจากรันจริงในรอบนี้
  </acceptance_criteria>
  <verify>
    <automated>grep -c 'secret\|pmx_test_\|whsec_' .planning/phases/09-extended-modules-uat/09-VERIFICATION.md</automated>
  </verify>
  <done>09-VERIFICATION.md ครบ 4 เกณฑ์ + REQ closure</done>
</task>

<task type="auto">
  <name>Task 6: commit (รายเส้นทาง, ไม่มี trailer)</name>
  <files>
    - docs/UAT-CHECKLIST.md
    - .planning/phases/09-extended-modules-uat/09-PLAN.md
    - .planning/phases/09-extended-modules-uat/09-VERIFICATION.md
  </files>
  <action>
git add เฉพาะ 3 เส้นทางด้านบน (ห้าม git add -A) → commit ด้วย git identity ของ repo
หัวข้อแบบ docs(09): … — ไม่มี Co-authored-by/Signed-off-by/Generated-by
ตรวจ git diff --cached --name-only ว่ามีเฉพาะ 3 ไฟล์
  </action>
  <acceptance_criteria>
    - git show --stat HEAD มีเฉพาะ 3 เส้นทาง
    - git log -1 --format=%B ไม่มี trailer ต้องห้าม
    - ไฟล์ต้องห้าม 5 เส้นทางไม่ถูกแก้ในรอบนี้
  </acceptance_criteria>
  <verify>
    <automated>git log -1 --format=%B | grep -icE 'co-authored-by|signed-off-by|generated-by'</automated>
  </verify>
  <done>commit เสร็จ สะอาด</done>
</task>

</tasks>

<verification>
- อัตโนมัติ: grep -c 'ยังไม่รัน (Phase 9)' docs/UAT-CHECKLIST.md ต้องเป็น 0 เมื่อครบทุกแถว
- อัตโนมัติ: grep ตรวจ secret pattern ในไฟล์ที่แก้ (pmx_*, whsec_*, setup_code, master key,
  postgres URL, TOTP secret) ต้องไม่พบ
- อัตโนมัติ: git log -1 trailer check + git show --stat ตาม Task 6
- manual: แถวที่เขียน PASS ทุกแถวต้องมี command+exit+output ในช่องเดียวกัน (ตรวจตอนเขียน)
</verification>

<success_criteria>
1. SDK/examples checklists pass (Go SDK, JS SDK, api-client, payment-tester, webhook receivers)
2. Every connector has a passing row or an explicitly-reasoned skipped row
3. Subscriptions, disputes, invoices/credit notes, payouts checklists pass
4. OIDC/MCP/audit rows pass or are marked not-configured with reason
</success_criteria>
