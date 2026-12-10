# xPay — เก็บ baseline ตรวจทุกโมดูล และพาแอปไปถึง UAT

คุณกำลังรับช่วงพัฒนา xPay ใน `/Volumes/M2_1TB/xdev/xPay` งานนี้มีทั้ง PayMux เดิม, PayMux Thai และ xPay Platform ใหม่ ให้ตรวจสิ่งที่มีจากโค้ดและผลทดสอบจริง ระบุว่าแต่ละโมดูลยังขาดอะไร แล้วลงมือแก้ตามลำดับ dependency จนได้ flow ที่ทดสอบได้บน sandbox/UAT

อ่าน AGENTS.md, CLAUDE.md และสกิลที่เกี่ยวข้องใน `.agents/skills/` เริ่มงานผ่าน GSD entry point ที่เหมาะสม ใช้ `.planning/` สำหรับสถานะ repo และ `xpay-platform/.planning/` สำหรับเฟสของ Platform

## 0. บังคับใช้ ZCode + GSD กับทุกงานและทุก session

ใช้ **ZCode เป็น primary coding agent** และ **GSD เป็น workflow และแหล่งสถานะหลักของโครงการ** กฎนี้ครอบคลุมทั้ง 7 worktree, ทุกโมดูล, phase, task, model, skill และ agent/subagent ที่ runtime รองรับ ใช้ความสามารถที่มีอยู่ก่อนเพิ่ม dependency และรักษา requirements, owner decisions และ architecture ที่อนุมัติไว้

### ตรวจ runtime และติดตั้งกฎถาวร

1. ตรวจเวอร์ชันและ configuration ของ ZCode/GSD รวมถึง native rules, hooks, skills, subagents, MCP, context compaction, token metrics, RTK, Headroom, AgenticCodebase, code index และ QA pipeline จัดทำ compatibility matrix จากการรันจริง
2. สำรอง configuration ก่อนแก้ ใช้ `AGENTS.md` และกลไก native rules ที่พิสูจน์แล้วว่า ZCode โหลดจริง ให้ root rules กระชับและอ้างรายละเอียดจากไฟล์ใน repo ตรวจ inheritance ใน worktree และโมดูลที่มี rules ของตัวเอง รวมถึง agent/subagent และ session ใหม่
3. ใช้ลำดับ Runtime Security Policy → Authorized Owner Instructions → Mandatory Project Rules → Business Invariants → Architecture Decisions → GSD Requirements → Module Rules → Agent Skills → Historical Memory เมื่อข้อขัดแย้งกระทบ business rule ให้บันทึกและขอ owner decision เฉพาะส่วนที่ติด
4. ตรวจ schema ก่อนปรับ native configuration หาก runtime ไม่รองรับ hook ให้ใส่ checkpoint และ resume เป็นขั้นตอน GSD โดยตรง เก็บสถานะและผลจริงในกลไกของ repo ที่มีอยู่

### Persistent memory, retrieval และ checkpoint

- GSD เป็นเจ้าของ task state, requirements, phase artifacts และ verification ส่วน `.memory/` ใช้เก็บข้อมูลเสริม เช่น invariants, decisions, facts, lessons, error index และ verified cases ใช้ไฟล์และเครื่องมือเดิมก่อน เริ่มจาก file-based memory ตามข้อจำกัดใน AGENTS.md
- ใช้ [context-policy.yaml](../.memory/context-policy.yaml) ทุก task โหลดกฎที่เกี่ยวข้อง งานปัจจุบัน GSD state, acceptance criteria, invariants และ security constraints เสมอ จากนั้นค้นเฉพาะส่วนที่จำเป็นตามลำดับ index → metadata → summary → exact source → full artifact
- Memory records ต้องมี `id`, `type`, `scope`, `content`, `source_ref`, `git_revision`, `verification_status`, `created_at`, `updated_at` และ `supersedes_id` ใช้สถานะ CANDIDATE, VERIFIED, STALE, SUPERSEDED, INVALIDATED ตามสัญญาของ repo ใช้เฉพาะ VERIFIED ที่ตรวจ source revision แล้วเป็นข้อเท็จจริง เก็บ revision history ของ owner decisions และห้ามเก็บ credentials, API keys, tokens หรือ secrets
- ใช้ token budgets เป็น soft targets ตาม policy ปรับความลึกเมื่อหลักฐานยังไม่พอ และรักษา protected context ได้แก่ rules, owner decisions, invariants, security constraints, active requirements, acceptance criteria, failed assertions และ active task state คงแหล่งอ้างอิงกับผลดิบให้เปิดตรวจได้
- หลังแต่ละ task และ milestone ที่ตรวจแล้ว รวมถึงก่อน compaction หรือจบ session ให้บันทึก checkpoint ใน GSD พร้อม task/phase, objective, requirement IDs, completed/pending, decisions, ไฟล์ที่แก้, worktree/branch/revision, ผลเทส, evidence refs, blockers และ next action ตรวจว่ากู้ checkpoint ได้
- เปิด session ใหม่ด้วยการโหลดกฎ กู้ GSD state ตรวจ Git revision และ working tree โหลด memory ที่จำเป็น แล้วทำงานต่อจาก checkpoint ล่าสุดที่ตรวจแล้ว
- เมื่อใช้ subagent ที่ runtime รองรับ ให้ส่ง task ID, objective, requirement/decision/invariant refs, ขอบเขตไฟล์, revision, acceptance criteria และ budget ให้ส่งกลับสถานะ ไฟล์ที่แก้ คำสั่งทดสอบ หลักฐาน blocker และ next action ใช้ project memory เดียวกัน และให้ primary agent ตรวจผลก่อนอัปเดต canonical state ป้องกัน concurrent writes ด้วย atomic write หรือ locking ตามกลไกที่มี

### เครื่องมือลด context และ token

- ใช้ AgenticCodebase เมื่อรองรับและ index ตรงกับ Git revision/working tree ค้น symbol, definition, references, dependencies, call graph และ change impact ก่อนเปิดทั้งไฟล์ หาก index ใช้ไม่ได้ ให้ใช้ ripgrep, Git, language server, AST หรืออ่าน source โดยตรง Git และ source เป็นหลักฐานอ้างอิง
- ใช้ RTK กับ CLI ที่ทดสอบว่าใช้ได้จริง ต้องเข้าถึง raw output และรักษา exit code, error messages, failed assertions, security warnings, SQL/migration errors และ stack traces ที่จำเป็น
- เปิด Headroom เฉพาะเมื่อเข้ากันได้กับ ZCode และ provider ใช้ compression แบบปรับตามงาน รักษา protected context และ bypass เมื่อเกิด invalid message, tool call failure หรือ QA regression
- ใช้ prompt caching เมื่อ provider รองรับ รักษา stable prefix และรายงาน cached tokens แยกจากจำนวน token ที่ลดจากการปรับ context

### QA, benchmark และเกณฑ์เสร็จ

- ใช้ workflow Restore → Retrieve → Research → Plan → Validate → Implement → Test → Verify → Save Memory → Update State → Next Task ทุก task มี acceptance criteria และหลักฐาน รัน QA gates ที่เกี่ยวข้องตาม QA-PLAN เมื่อ FAIL ให้หา root cause แก้ รันซ้ำ แล้วตรวจผล ห้ามนับ mock เป็นหลักฐานของ critical business flow จริง
- เพิ่มหรือใช้ automated tests ที่มีอยู่สำหรับ rule/subagent inheritance, fresh context reset, session restart, task resume, model switching, requirement/decision/invariant recall, stale หรือ contradictory memory, failed assertion preservation, concurrent writes, secret leakage, RTK raw fallback, Headroom compatibility, index fallback และ GSD regression ทดสอบ recovery จาก fresh context โดยไม่ส่งประวัติแชตเดิม
- วัด baseline และผลหลังปรับด้วย workload กับ acceptance criteria เดียวกัน แยก input/output/cached/subagent/retrieval/summarization/retry tokens วัด total tokens ต่อ completed task, เวลา, recall, resume success, repeated work และ QA regression เป้าหมายคือลดอย่างน้อย 50% สำหรับ representative context-heavy workloads และ 70–90% เมื่อ context ซ้ำสูง โดย protected requirement/owner decision recall และ task resume success ต้องได้ 100% ในชุดทดสอบ และไม่มี critical QA regression หรือ secret leakage ที่ตรวจพบ รายงานตัวเลขที่วัดจริงหรือ measurement blocker
- ใช้เอกสารและ utilities เดิมก่อน เติมเฉพาะช่องว่างใน `docs/ai/` สำหรับ context architecture, memory protocol, rule inheritance, GSD integration, compatibility matrix, token benchmark และ troubleshooting รวม native rules, skills, retrieval/checkpoint/validation utilities, automated tests, benchmark scripts และ recovery commands ตามผล discovery
- ถือว่า workflow ใช้ได้เมื่อ rules โหลดจริง, memory/retrieval/checkpoint/resume ผ่าน fresh-context recovery, ฟังก์ชันเดิมและ QA gates ผ่าน และรายงานตัวเลข benchmark ที่วัดได้ ส่งรายชื่อไฟล์ กฎและ skills ที่ติดตั้ง ความสามารถที่รองรับ คำสั่งและผลเทส ตัวเลขก่อน/หลัง blockers และคำสั่งใช้งานประจำวัน/กู้คืน

## 1. เก็บ baseline ก่อนเริ่มแก้หรือกระจายงาน

ตรวจซ้ำด้วย `git worktree list --porcelain`, `git status --short --branch`, `git rev-parse HEAD` และ `git diff` ใน checkout ที่เกี่ยวข้อง ตรวจ Git ของ `paymux-thai` แยกด้วย เพราะ parent repo เก็บเพียง submodule ref

| # | Worktree | Branch และ HEAD ที่ตรวจล่าสุด | ขอบเขตงาน |
|---|---|---|---|
| 1 | `/Volumes/M2_1TB/xdev/xPay` | `main` · `8a832f08` | จุดตรวจ baseline, รวมงาน, CI/release, เอกสารและ integration tests |
| 2 | `/Users/xpop/.zcode/worktrees/966d/xPay` | detached HEAD · `a53be7cd` | ตรวจประวัติและเทียบฐานเก่า ถ้าจะลงมือแก้ให้ใช้ branch งานจาก baseline ที่ตรวจแล้ว |
| 3 | `/Volumes/M2_1TB/xdev/xPay-backend` | `wt/backend` · `5b5d777a` | Runtime, DB, Identity/RBAC, Wallet, Asset, Ledger, Settlement, API และ Events |
| 4 | `/Volumes/M2_1TB/xdev/xPay-connectors` | `wt/connectors` · `5b5d777a` | PromptPay, AutoPeer, provider adapters, SMS/Android/OCR, ฝาก–ถอน, Matching และ Reconciliation |
| 5 | `/Volumes/M2_1TB/xdev/xPay-frontend` | `wt/frontend` · `5b5d777a` | Customer Web, Admin Web, Dashboard UX และ browser E2E |
| 6 | `/Volumes/M2_1TB/xdev/xPay-modules` | `wt/modules` · `5b5d777a` | P2P, Escrow, Disputes, Trading, Referral/MLM, Buyback, Commission, Pool, ZK และ Game Sandbox |
| 7 | `/Volumes/M2_1TB/xdev/xPay-payment-tester` | `feat/payment-test-app` · `5b5d777a` | Payment tester, sandbox fixtures, checkout/deposit/withdraw UAT และหลักฐานทดสอบ |

### สิ่งที่ทราบจากรอบก่อน

- `make test` ผ่านใน working tree ของ repo หลักและ `paymux-thai` หลังแก้ nested-module scanner, ย้าย SQL PromptPay เข้า store, ติดตั้ง Bun 1.4.3, แก้ release script ให้รองรับ Bash/tar บน macOS และลงทะเบียน PromptPay ใน framework
- PromptPay แบบจำลองผ่านบน SQLite และ PostgreSQL 18 พร้อมทดสอบสลิปสังเคราะห์ ให้ตรวจ PostgreSQL 17 เพิ่มตามเป้าหมายของ Platform
- ผลเหล่านี้ยังไม่ได้ผูกกับ clean checkout หรือ GitHub Actions หลังแก้ `main` ยังมีไฟล์แก้ CI, examples และ `xpay-platform/` ที่ไม่ได้ commit
- `paymux-thai` อยู่บน `feature/thai-payment-gateway` ที่ `f49ed7b` ณ รอบตรวจล่าสุด และมีทั้งไฟล์แก้กับไฟล์ใหม่ รวมถึง PromptPay, Android bridge และ migrations
- Worktree ของ payment tester มี `examples/payment-tester/` ที่ยัง untracked

### ขั้นตอนเก็บ baseline

1. บันทึก branch, HEAD, upstream, submodule ref, tracked diff และรายการ untracked ของทุก worktree แยกงานที่จะใช้ต่อออกจากไฟล์เครื่องมือ ข้อมูลทดสอบ และ secrets
2. ตรวจว่าไฟล์ที่จำเป็นต่อ build/test อยู่ใน commit ไหนและยังขาดไฟล์ไหน เก็บงานที่เกี่ยวข้องเป็น checkpoint บน branch งานตามกติกา repo ถ้าต้องเก็บการเปลี่ยนแปลงใน submodule ให้บันทึก commit ของ submodule ก่อน แล้วจึงบันทึก parent ref ให้ตรงกัน
3. ทดสอบจาก clean checkout ที่อ้างถึง checkpoint นั้นได้จริง อย่างน้อย `make test` ของ Go ทั้งสอง repo, release tests ด้วย Bun 1.4.3 และ Rust fmt/clippy/test เมื่อ checkout นั้นมี `xpay-platform/` แล้ว
4. ส่ง baseline summary ระบุว่า commit ใดผ่านเช็กใด และ worktree ไหนต้องรับ baseline ใหม่ก่อนเริ่มงาน รักษางานที่เจ้าของทำค้างไว้ ห้าม reset, clean, force-push หรือเพิ่มไฟล์ secrets เข้า Git

## 2. โมดูลที่ต้องตรวจและทำต่อ

### Worktree 1 — รวมงาน, PayMux เดิม, CI และ Release

- ตรวจ Go Hub, Hosted Checkout, Dashboard, SDK, Framework, public website และ release ว่า build/test จาก commit ที่ระบุได้และมี assets ครบ
- ตรวจ API snapshot, connector capability matrix, release archive, checksum, install script และ browser smoke บน candidate เดียวกัน
- ทำ matrix ราย connector ที่จะเปิด ครอบคลุม payment, refund, payout, subscription, dispute, webhook, fees และ reconciliation ตาม capability ที่รองรับ ตรวจ pay links, invoice, domain/TLS, notifications และ SDK ตาม launch scope
- เกณฑ์ผ่านคือผลของ CI/release อ้างกลับได้ถึง commit และ submodule ref เดียวกัน พร้อมหลักฐาน sandbox ของเส้นทางที่เปิดให้ลูกค้าใช้

### Worktree 3 — Backend และฐานการเงินของ xPay Platform

1. **Runtime, DB และ migrations** — Phase 02 มี API `/health`, `/ready` และ worker ที่อ่าน outbox มาเขียน log ตรวจ runtime จากโค้ด แล้วเติม startup/readiness, migrations และการกู้คืนที่ทดสอบทั้ง SQLite กับ PostgreSQL 17 ตาม AC-DB-01–04
2. **Identity, KYC/Risk และ RBAC** — ทำสมัครและยืนยัน, activation ที่สร้าง wallet ครบ, login, refresh rotation, MFA, recovery, freeze และสิทธิ์ customer/operator/finance/auditor เกณฑ์ผ่านคือ retry activation ได้ wallet เดิม และอ่านหรือแก้รายการข้ามบัญชีไม่ได้
3. **Asset, Wallet, Ledger และ Settlement** — รอ D02 สำหรับนโยบายสินทรัพย์และ precision ใช้ integer atomic units ทำ reserve/release/reversal และ rebuild ยอด AVAILABLE/RESERVED/LOCKED/PENDING ให้ settlement โพสต์ ledger, projection, settlement record และ outbox ใน transaction เดียวกัน ใช้ compensating entries สำหรับ reversal เกณฑ์ผ่านคือยอดสมดุลต่อสินทรัพย์ ไม่มีเงินติดลบ เล่นซ้ำไม่โพสต์ซ้ำ concurrent debit ไม่ใช้เงินเกิน และกู้คืนยอดจากรายการต้นทางได้
4. **REST, GraphQL, Outbox, Webhook และ SSE** — ทำ route ให้ตรงกับ OpenAPI/GraphQL contract ตรวจ resource ownership, pagination และ input validation ให้ worker ส่ง outbox ผ่าน DB polling พร้อม retry/dedup/replay และให้ SSE กลับมาอ่านจาก event ล่าสุดได้ เกณฑ์ผ่านคือ restart แล้วส่งงานค้างต่อได้ ส่งซ้ำไม่มีผลทางการเงินซ้ำ และ event ไม่รั่วข้ามบัญชี

### Worktree 4 — PromptPay, Provider และระบบรับ–จ่าย

#### PromptPay และหลักฐานชำระ

- `paymux-thai` ตอนนี้ยืนยันผลผ่าน simulation ใน Test mode ให้เดินงาน provider ใน Git checkout ของ submodule ที่ถูกต้อง แล้วอัปเดต parent ref ตอนรวมงาน
- ขอช่องทางยืนยันยอดจากธนาคารหรือผู้ให้บริการที่ได้รับอนุญาตและ sandbox ตรวจ ownership, amount, currency, reference และสถานะสุดท้ายก่อนยืนยัน
- ตรวจ Android notification forwarder และ Thai bridge แยกกัน ระบุว่าจะใช้ตัวไหน ทดสอบ enrollment, credential rotation, offline retry, รูปแบบข้อความจริง และ notification/slip ซ้ำ ตรวจ Tesseract และโมเดลภาษาใน image ที่จะ deploy
- SMS, Android notifications และ OCR เป็นหลักฐานประกอบ ผลยืนยันการเงินต้องมาจากแหล่งที่เชื่อถือได้หรือ manual reconciliation ที่ได้รับอนุญาตและมี audit
- เกณฑ์ผ่านคือ checkout → ยืนยันยอดจาก sandbox → ชำระสำเร็จหนึ่งครั้ง → webhook และ statement ตรงกัน พร้อมกรณียอดผิด เลขอ้างอิงซ้ำ และยอดเท่ากันหลายออเดอร์

#### AutoPeer, Deposit, Withdrawal, Matching และ Reconciliation

- รอ D01 สำหรับเวอร์ชันคู่มือ API/BO, sandbox และกติกายืนยันสถานะ
- รองรับฝากบางส่วน หมดอายุ และยกเลิก ถอนแบบ reserve ก่อนส่งและคง hold เมื่อผลไม่ชัด Matching ต้องรองรับ partial และกันการจัดสรรซ้ำ
- เชื่อม provider reference และ statement กับ ledger ทำ exception queue และบันทึกผู้อนุมัติและเหตุผลเมื่อแก้ด้วยมือ
- เกณฑ์ผ่านคือฝากและถอนใน sandbox ครบวงจร รวม timeout, duplicate callback, partial settlement, restart และผลต่างที่ตรวจสอบย้อนกลับได้

### Worktree 5 — Customer Web, Admin Web และ Browser E2E

- Customer เริ่มจาก login, wallet, checkout/ฝาก, ถอน, history และสถานะค้างตรวจ อ่านยอดและสถานะจาก backend เปิดเมนูอื่นเมื่อ API ของฟีเจอร์นั้นผ่าน acceptance
- Admin เริ่มจากคิว KYC/risk, ถอน, matching, reconciliation, disputes และหน้าดู ledger/audit ให้การเปลี่ยนสถานะสำคัญมี permission, reason และ maker-checker
- ทำหน้าจอให้ใช้บนมือถือผ่านเว็บได้ แสดงค่าธรรมเนียมและขั้นตอนเมื่อรายการค้าง
- เกณฑ์ผ่านคือ browser E2E กับ backend จริงใน UAT แยก customer, operator, finance และ auditor ตรวจทั้ง flow สำเร็จ การเข้าถึงข้ามบัญชี และการอนุมัติผิดสิทธิ์

### Worktree 6 — โมดูลธุรกิจหลัง Financial Core

- **P2P/Escrow/Disputes** — ทำ offer/order, reserve, deadline ฝั่ง server และ dispute ผู้ใช้กด mark paid ได้ การปล่อย escrow ต้องมีผลยืนยัน ทดสอบ concurrent orders, oversell, expiry และ dispute race
- **Trading** — ทำ pairs, orders, fees, precision และ limits หลังได้กติกา รอ D03 ก่อนใช้ค่า 0.03 ทดสอบข้อจำกัดราคา/ปริมาณและการบันทึกผลซ้ำ
- **Referral/MLM, Buyback, Commission** — รอ D04 สำหรับ sponsor policy, buyback แบบสมัครใจ, eligibility และ caps เก็บประวัติ ป้องกัน referral cycle และจ่าย commission จากรายได้ที่เข้าเกณฑ์ด้วย versioned rules และ reversal
- **Credit Pool** — ทำ reserve/allocate/redeem ตามสิทธิ์ เกณฑ์ผ่านคือ redeem ซ้ำไม่มีผล จัดสรรรวมไม่เกิน pool และหนี้สินตรงกับ ledger
- **ZK Research และ Game Sandbox** — แยกจาก settlement ใช้เครดิตสังเคราะห์ที่แลกเงินจริงไม่ได้ รอ D05 สำหรับ provider ทดสอบ callback ซ้ำ, reversal และ reconciliation ใน sandbox

### Worktree 7 — Payment Tester และ UAT Fixtures

- ตรวจ `examples/payment-tester/`, `examples/deposit-withdraw-sandbox/` และ `examples/promptpay-checkout/` ว่ามีส่วนไหนซ้ำและแต่ละตัวใช้ทดสอบอะไร
- ตัวอย่างฝาก–ถอนใช้ยอดในหน่วยความจำ ส่วน PromptPay Checkout ใช้ test key ให้เพิ่ม UAT scenarios ที่ผูก sandbox backend ตามขอบเขตที่อนุญาต และเก็บ expected vs actual โดยไม่ใช้ production credentials
- ครอบคลุมสำเร็จ ยอดไม่พอ ยอดผิด callback ซ้ำ timeout retry restart และ reconciliation mismatch
- หากนำ UI ไปใช้กับลูกค้าจริง ให้ต่อ authentication, backend ที่บันทึกถาวร และสิทธิ์ระดับรายการก่อน เกณฑ์ผ่านคือประวัติยังอยู่หลัง restart และผู้ใช้เห็นเฉพาะยอดและรายการของตัวเอง

### ข้าม worktree — Security, Operations และ ZCode workflow

- Worktree 1 ทำ integration/UAT release candidate ตั้งค่า staging isolation, TLS, secrets, monitoring, alerting, backup/restore, rollback และ runbook ให้ Worktree 3–7 ส่ง test evidence ของส่วนตัวเองกลับมารวม
- ใช้ `.planning/` เป็นสถานะหลักและ `.memory/` เป็นข้อมูลประกอบ ตรวจ checkpoint/resume, code index และ protected context จากผลจริง ขอ owner decision ก่อนสร้าง Shared Memory MCP หรือ Local Memory Agent ตาม AGENTS.md

## 3. ลำดับลงมือและเงื่อนไขใช้งานจริง

1. เก็บ baseline และทำ gap matrix ทุกโมดูล แล้วพิสูจน์ว่า CI ทำซ้ำจาก checkout ใหม่ได้
2. ทำ PromptPay sandbox แบบรับชำระอย่างเดียวให้ครบ checkout, verified payment, webhook, statement และ dashboard สำหรับตรวจรายการผิดปกติ ถ้ายังไม่มี provider ที่อนุญาต ให้บันทึก blocker และเดินงานที่ไม่ติด provider
3. ทำ Identity → Wallet/Ledger/Settlement → Deposit/Withdrawal/Matching → Customer/Admin UAT ตาม dependency ของ Platform
4. ทำ P2P, Trading, Referral, Pool และ Game ตาม roadmap และ owner decisions
5. ถ้ารุ่นแรกเปิดเฉพาะรับชำระ ให้ประเมินการเปิดแบบจำกัดขอบเขตของ PayMux Thai ถ้ารวมกระเป๋าและถอน ให้กำหนด Wallet, Ledger, reserve, payout และ reconciliation เป็นเกณฑ์ก่อนเปิดรุ่นแรก บันทึกคำตัดสินของเจ้าของไว้ใน planning
6. ก่อนเงินจริง รัน G01–G21 ที่เกี่ยวข้องและ browser E2E ตาม scope ให้ G09, G10, G11, G12, G17, G18 ผ่านพร้อมหลักฐาน ทดสอบ backup/restore, rollback และ alerting ขอ D08 สำหรับเกณฑ์ load test และ D06 สำหรับอนุมัติเปิดเงินจริง ระหว่างนี้ใช้เฉพาะ local/sandbox/UAT และปิดเงินจริงไว้

## 4. เอกสารและกติกาที่ต้องยึด

- ใช้ [STATE](../xpay-platform/.planning/STATE.md), [ROADMAP](../xpay-platform/.planning/ROADMAP.md) และ [REQUIREMENTS](../xpay-platform/.planning/REQUIREMENTS.md) สำหรับลำดับและสถานะ ใช้ [DECISIONS-REQUIRED](../xpay-platform/docs/DECISIONS-REQUIRED.md) สำหรับ D01–D09
- ใช้ [QA-PLAN](QA-PLAN.md), [PAYMENT-INVARIANTS](PAYMENT-INVARIANTS.md), [ARCHITECTURE](../xpay-platform/docs/ARCHITECTURE.md), [STATE-MACHINES](../xpay-platform/docs/STATE-MACHINES.md), [DATABASE-ACCEPTANCE](../xpay-platform/docs/DATABASE-ACCEPTANCE.md) และ [EVENT-CATALOG](../xpay-platform/docs/EVENT-CATALOG.md) เทียบกับ runtime ใช้ [MASTER-PROMPT-XPAY-PLATFORM](MASTER-PROMPT-XPAY-PLATFORM.md) สำหรับขอบเขตฟีเจอร์
- เมื่อเอกสาร stack ขัดกัน ให้ใช้ D09 และ [ADR 0002](../xpay-platform/docs/adr/0002-storage-backend-sqlite-and-postgresql.md) เป็นหลัก ฝั่ง Platform ใช้ Rust/Axum/Tokio/sqlx, SQLite เป็น demo default, PostgreSQL 17 และ DB outbox polling
- ห้ามเพิ่ม GoClaw, Pi, ZCode backend integration, agent runtime ใหม่, SurrealDB, Redis, NATS/JetStream, Kafka หรือ Kubernetes รักษา upstream history และ license และห้ามเข้าถึงระบบชำระเงิน production
- เจอ owner decision ให้บอก decision ID, คำถาม และส่วนที่ถูกบล็อก แล้วเดินงานส่วนอื่นต่อ ใช้ผล Go และ Rust แยกกัน และระบุชัดว่าผลมาจาก simulator, provider sandbox หรือ UAT

## 5. สิ่งที่ต้องส่งกลับเมื่อจบแต่ละช่วง

- Gap matrix หนึ่งแถวต่อโมดูล มี worktree, branch, base/head, submodule ref, path หลักฐาน, สิ่งที่มี, สิ่งที่ขาด, owner blocker, งานถัดไป และ acceptance test
- Baseline summary ที่เปิด checkout ซ้ำได้ ระบุสิ่งที่ยังอยู่ใน working tree และผล integration tests บน commit ที่รวมงานแล้ว
- รายงานแต่ละ gate พร้อมคำสั่งจริง, exit code และ output สั้น ๆ ใช้ PASS / FAIL / BLOCKED / NOT_APPLICABLE ตาม QA Plan และบอกว่าเช็กไหนยังไม่ได้รัน
- Verdict แยกตามระดับ Demo, Provider Sandbox, UAT และ Production พร้อมเหตุผล แล้วอัปเดต GSD state ให้ตรงกับหลักฐานล่าสุด

เริ่มรอบแรกด้วย baseline summary และ gap matrix จากทั้ง 7 worktree จากนั้นลงมือปิดช่องว่างแรกที่ทำได้ทันที พร้อมรันเทสและรายงานผล
