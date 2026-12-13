# คู่มือไทย: โมดูลขยาย (SDK, connectors, billing, OIDC, MCP, audit, health)

สรุปวิธีใช้งานโมดูลขยายภาษาไทย สำหรับพื้นที่ **11 (Phase 9 — Extended modules)** ของ [UAT-CHECKLIST](UAT-CHECKLIST.md) — ขั้นตอน → ผลที่คาด → วิธีแก้ปัญหา แต่ละหัวข้อผูกกับตารางตรวจสอบย่อย 11.1-11.10

## SDK และตัวอย่าง

**Go SDK**
```sh
cd sdk/go && go vet ./... && go test -count=1 -race ./...
```
**ผลที่คาด:** ผ่านทุก test exit 0

**JavaScript SDK**
```sh
bun install --cwd sdk/js --frozen-lockfile
bun run --cwd sdk/js typecheck && bun run --cwd sdk/js test && bun run --cwd sdk/js build
```
**ผลที่คาด:** typecheck + test + build exit 0 — ดู [JavaScript SDK](javascript-sdk.md)

**examples/api-client** (raw HTTP ไม่พึ่ง SDK)
```sh
go test -count=1 ./examples/api-client/...
XPAY_URL=… XPAY_API_KEY=… XPAY_IDEMPOTENCY_KEY=… go run ./examples/api-client
```
**ผลที่คาด:** test ผ่าน และสร้าง payment ได้ — ดู [Application integration](api-guide.md)

**examples/payment-tester**
```sh
cd examples/payment-tester && bash uat/run.sh
```
**ผลที่คาด:** `results.json` ทุก scenario ผ่าน (exit 0)

**Webhook receivers (Go / JS / Python)**
```sh
python3 -m unittest discover -s examples/webhook-receiver -p 'test_*.py'
node --test examples/webhook-receiver-js/receiver.test.mjs
go test -count=1 ./examples/webhook-receiver-go/...
```
**ผลที่คาด:** ทั้งสามชุด exit 0; รับ signed delivery จริงบน local demo แล้วมี event ใน inbox — ดู [คู่มือ Webhook](th-webhooks.md) — ตามพื้นที่ 11.1 ของ [UAT-CHECKLIST](UAT-CHECKLIST.md)

## Connector และ capability matrix

1. ตรวจ matrix ตรงกับโค้ด connector: `go run ./scripts/capmatrix -check`
2. รันชุดทดสอบ connector ทั้งหมด: `go test -count=1 ./connectors/...`
3. **simulator** ต้องรันผ่านเสมอในโหมดทดสอบ (payment/refund/dispute/payout)
4. connector ตัวอื่น (cashfree, paddle, payu, razorpay, stripe, whop, zoho, remote): รัน sandbox ถ้ามี credentials — ไม่มีก็**ข้ามพร้อมเหตุผล** ห้ามปั้นผล

**ผลที่คาด:** matrix check exit 0, tests ทุกตัว `ok`, แถว live ที่ข้ามมีเหตุผลกำกับ — ตามพื้นที่ 11.2; รายละเอียดแต่ละตัวดูที่ [Connector capabilities](capabilities.md) และ [Connector development](connectors.md)

## Subscription

1. สร้าง: `POST /v1/subscriptions` (amount, currency, interval, Idempotency-Key) — ต้องมี route ที่รองรับ purpose `subscription`
2. ผลเริ่มต้น: `status=incomplete` พร้อม `checkout_url`
3. ลูกค้า authorize ผ่าน checkout → `status=active`
4. renewal: ใช้ `POST /dashboard/subscriptions/{id}/simulate-renewal` แล้วถ้า event ไม่เข้าให้รัน `POST /dashboard/reconciliation/run` — ตรวจ `renewals_done` + payment/renewal + invoice
5. ยกเลิก: `POST /v1/subscriptions/{id}/cancel`

**ผลที่คาด:** incomplete → active → renewal เพิ่ม + canceled — ตามพื้นที่ 11.3; โมเดลและข้อจำกัดดูที่ [Subscriptions and invoicing](billing.md)

## Dispute

1. บน payment ที่ captured: `POST /dashboard/payments/{id}/simulate-dispute` (reason เช่น `product_not_received`)
2. dispute ปรากฏที่ `/dashboard/disputes` ในสถานะ `needs_response`
3. ส่ง evidence: `POST /dashboard/disputes/{id}/evidence` (notes + ไฟล์) → `under_review`
4. จบด้วย webhook `dispute.won` (ลายเซ็นถูกต้อง) หรือ `POST /dashboard/disputes/{id}/accept` → ผลจริงบน simulator = `lost` (ผู้ให้บริการ simulator ยอมความ dispute — บนผู้ให้บริการจริง ผลขึ้นกับนโยบายของผู้ให้บริการ)

**ผลที่คาด:** เปลี่ยนสถานะตาม lifecycle และเห็น ledger `Dispute hold` / `Dispute release` — ตามพื้นที่ 11.4

## Invoice และ credit note

1. เปิดการออกใบแจ้งหนี้: สร้าง **Tax entity** (ชื่อ, ที่อยู่, GSTIN) แล้วตั้ง app's Tax tab — tick *Issue invoices* + เลือก entity
2. payment สำเร็จ → `GET /v1/invoices?payment_id=…` มีเอกสาร + `pdf_ready=true`
3. โหลด PDF: `GET /v1/invoices/{id}/pdf`
4. credit note จาก dispute: `POST /dashboard/disputes/{id}/credit-note` แล้วดูที่ `/v1/credit_notes?payment_id=…`

**ผลที่คาด:** invoice + PDF เปิดได้; credit note link กับ invoice/dispute — ตามพื้นที่ 11.5; รายละเอียดดูที่ [GST invoice setup](billing.md#gst-invoice-setup) และ [Retrieve documents](billing.md#retrieve-documents)

## Payout

1. สร้าง key ที่มี scope `payouts:write` **โดยเฉพาะ** (scope อื่นยิง payout ไม่ได้)
2. บัญชีผู้ให้บริการต้องมี purpose `payout` และ connector ที่รองรับ ผูกกับ app
3. `POST /v1/payouts` (amount, currency, beneficiary, **Idempotency-Key** บังคับ) → `status=pending`
4. `GET /v1/payouts/{id}` ติดตามจน `succeeded` — beneficiary แสดงแบบ masked

**ผลที่คาด:** key ที่ไม่มี scope → 403; payout → pending → succeeded — ตามพื้นที่ 11.6; ดูเพิ่มที่ [Payouts are separate](billing.md#payouts-are-separate)

## OIDC

1. ตั้ง env `XPAY_OIDC_*` (issuer, client id, secret) ตาม [Dashboard single sign-on](configuration.md#dashboard-single-sign-on)
2. ถ้าตั้งแล้ว: หน้า login เสนอปุ่ม OpenID Connect sign-in (PKCE); redirect URI = `<XPAY_BASE_URL>/dashboard/login/oidc/callback`; ผู้ใช้ใหม่สร้างจาก allowed domain
3. ถ้า **ไม่ได้ตั้ง**: หน้า login ไม่มี SSO — รายงาน **NOT_CONFIGURED** พร้อมเหตุผล ห้ามปั้นว่าผ่าน

**ผลที่คาด:** configured → sign-in flow ทำงาน; ไม่ configured → not-configured + เหตุผล — ตามพื้นที่ 11.7 (รอบ UAT ไม่มี `XPAY_OIDC_*` ใน env → NOT_CONFIGURED)

## MCP

1. discovery: `GET /.well-known/oauth-protected-resource/mcp` → metadata (authorization server, scopes)
2. เชื่อม client (เช่น Claude Code): `claude mcp add --transport http xpay https://<host>/mcp`
3. user ที่มีสิทธิ์ `agent.connect` (operator/admin) approve บนหน้า consent เลือก scopes/mode/apps
4. เรียก `POST /mcp` โดยไม่มี token → 401 `invalid_token` (คาดหวัง)

**ผลที่คาด:** discovery 200, ไม่มี token → 401, ชุด test endpoints ผ่าน — ตามพื้นที่ 11.8; ดูที่ [Connecting an AI client (MCP)](mcp.md)

## Audit และ logs

1. เปิด `/dashboard/audit` (ต้องมีสิทธิ์อ่าน) — เห็น actions ของกิจกรรมต่าง ๆ (key, routing, tax, dispute, payout …)
2. เปิด `/dashboard/logs` ดู errors/jobs และ export เป็น `GET /dashboard/logs.jsonl`

**ผลที่คาด:** ตาราง audit มีรายการจริง; logs export ได้ — ตามพื้นที่ 11.9; สิทธิ์ดูที่ [Access control](access-control.md)

## Health และ metrics

1. `curl -fsS <hub>/healthz` → `{"status":"ok"}`; `curl -fsS <hub>/readyz` → `{"status":"ready"}`
2. metrics อยู่บน internal port (วัดด้วย `lsof` ดู process จริง) — `curl -fsS 127.0.0.1:<internal-port>/metrics`

**ผลที่คาด:** health endpoints ตอบค่าที่คาด exit 0; `/metrics` scrape ได้มี counter จริง เช่น `paymux_build_info` — ตามพื้นที่ 11.10; ดูวิธีรัน benchmark ที่ [Performance](performance.md)

## แก้ปัญหา

| อาการ | สาเหตุที่เป็นไปได้ | วิธีแก้ |
|---|---|---|
| subscription สร้างไม่ได้ `422 no_route` | ไม่มี route ที่รองรับ purpose `subscription` | เพิ่ม purpose บนบัญชีและใส่บัญชีใน rule ของสกุลเงินนั้น |
| renewal ไม่เข้า (`renewals_done` ไม่ขึ้น) | auto-webhook ของ simulator ล้ม (transport) | รัน reconciliation แล้วตรวจซ้ำ — ดูพื้นที่ 11.3 |
| invoice PDF ยังไม่ได้ | PDF render ยังไม่จบ | retry ตาม `Retry-After` แล้วเรียก `/pdf` ใหม่ |
| payout 403 | key ไม่มี `payouts:write` | สร้าง key ที่มี scope นี้โดยเฉพาะ |
| OIDC ไม่ขึ้นบน login | ไม่มี `XPAY_OIDC_*` | ตั้ง env ตาม configuration — ไม่งั้นรายงาน not-configured |
| MCP 401 ตลอด | ไม่ได้ OAuth token จาก consent flow | เชื่อมผ่าน client ที่ register ตัวเองและ approve ด้วย user ที่มี `agent.connect` |
| metrics 404 | ยิงพลาดพอร์ต internal | หาพอร์ตจริงจาก process ด้วย `lsof` แล้ว curl พอร์ตนั้น |
