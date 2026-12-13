# REQUIREMENTS — GSD (milestone v1.1: Platform Demo & UAT)

> REQ-ID format: `[CATEGORY]-[NUM]`. Current milestone scope is below;
> the previous milestone (v1.0 Token-Efficient Persistent Memory) requirements
> are kept intact in the second section. Auto-approved (GSD YOLO, owner
> delegated decisions 2026-12-12).

## Milestone v1.1 — Platform Demo & UAT (current)

### Environment & Owner Gates (Phase 7)

- [x] **ENV-01**: A staging deployment with a fixed URL is reachable and documented as the standard UAT environment
- [x] **ENV-02**: Owner can run the existing automated gates (smoke/CI subset) against the target environment and record command + exit code + evidence per run
- [x] **ENV-03**: Local demo environment (hub + simulator + payment-tester per quickstart) is documented for owner-side reproduction

### UAT Checklists — Full Platform (Phases 7–9)

- [x] **UAT-01**: Every platform area has a UAT checklist with steps, expected result, and an evidence/status column (inventory covers: setup, API `/v1`, dashboard, pay page, simulator, webhooks outbound/inbound, refunds, apps/keys, providers/routing, settings)
- [x] **UAT-02**: Core money path checklist passes on staging: create payment → open checkout → simulator succeed → status confirmed via `GET /v1/payments/{id}` (never from return URL)
- [x] **UAT-03**: Refund flow checklist passes: refund created → refunded amount reflected on payment + ledger evidence
- [x] **UAT-04**: Dashboard walkthrough checklist passes: first-run setup, sign-in, providers, payments, apps, settings sections all usable
- [x] **UAT-05**: Webhook checklist passes: outbound signed delivery received by a receiver example and inbound provider webhook verified
- [x] **UAT-06**: Merchant can walk the staged demo end-to-end using only the Thai guide (no agent assistance) — รันครบ 3 ขั้นตามคู่มือ 2026-12-13 โดย **agent ตาม owner decision วันเดียวกันที่ยกเว้นข้อกำหนด human-only** (ผลใน UAT-CHECKLIST §12 ระบุว่า agent-run ตรง ๆ)
- [x] **UAT-07**: SDK/examples checklists pass: Go SDK, JS SDK, `examples/api-client`, `examples/payment-tester`, webhook receivers (Go/JS/Python)
- [x] **UAT-08**: Connectors checklists pass for every connector: simulator always; real providers in sandbox/test mode where available, with blocked/skipped rows explicitly marked and reasoned
- [x] **UAT-09**: Subscriptions, disputes, invoices/credit notes, and payouts checklists pass (create → lifecycle event → evidence) — หลักฐาน 2 แถวที่ขัดจริงแก้แล้ว (dispute accept→lost, commit 1f100041)
- [x] **UAT-10**: Admin/platform checklists pass: OIDC (if configured), MCP endpoints, audit/logs views, health/metrics — audit row แก้เป็น 25 rows/ไม่มี payout (1f100041) + MCP full OAuth flow รันครบบน staging EXIT=0 (83fb9971)

### Thai Usage Docs (Phase 10)

- [x] **DOC-01**: Thai usage summaries exist in `docs/` covering each platform area (quickstart-style: steps + expected result + troubleshooting)
- [x] **DOC-02**: Docs index links every Thai summary (discoverable from `/docs`)
- [x] **DOC-03**: Every UAT checklist links to its corresponding usage doc section (checklist ↔ doc traceability)

### UI Help (Phase 11)

- [x] **HELP-01**: Home site shows a Thai overview help section linking to the usage docs — section#thai-help + 11 ลิงก์จาก catalog (68011aa9)
- [x] **HELP-02**: Dashboard shows contextual help links per major page (Payments, Providers, Apps, Settings, …) pointing at the Thai docs — XPAY_DOCS_BASE_URL pipeline + page-help ×4 + Go tests (68011aa9)
- [x] **HELP-03**: All UI help links resolve (no broken/404 links; verified by check) — scripts/check-ui-doc-links.ts exit 0, wired into ci.sh (68011aa9)

### Out of Scope (v1.1)

- Automating every UAT path — v1 is checklists + existing smoke/CI; deeper automation is a later milestone
- Production deployment / real-money flows — UAT runs on staging with test mode
- Replacing or pausing the xpay-platform track (phases 00–13) — this milestone is repo-root legacy product work
- Replacing the v1.0 memory milestone requirements — they remain in the section below

## Previous milestone v1.0 — ZCode + GSD Token-Efficient Persistent Memory

> Source of truth for that scope: `.planning/BRIEF-full-zcode-gsd-persistent-memory.md`
> (owner full brief, 2026-12-06 — primary; supersedes the condensed
> `.planning/IDEA-token-efficient-memory.md` where they differ).
> Auto-approved (GSD auto mode, YOLO). REQ-ID format: `[CATEGORY]-[NUM]`.

## v1 Requirements

### Persistent Memory (GSD supplemental layer) — Phase 02

- [x] **MEM-01**: Owner can retrieve every confirmed decision with source reference, verification status, timestamp, and project revision from `.memory/DECISIONS.jsonl`
- [x] **MEM-02**: Owner can read business/security invariants that are never compressed or dropped from `.memory/INVARIANTS.md`
- [x] **MEM-03**: Agent can recall past lessons with source+status+timestamp+revision from `.memory/LESSONS.jsonl`
- [x] **MEM-04**: Agent can look up prior errors and their root-cause fixes from `.memory/ERROR_INDEX.jsonl`
- [x] **MEM-05**: Context loading policy is machine-readable and enforced via `.memory/context-policy.yaml`
- [x] **MEM-06**: All 8 GSD canonical artifacts (PROJECT, REQUIREMENTS, ROADMAP, STATE, CONTEXT, PLAN, SUMMARY, VERIFICATION) exist and remain the canonical state — `.memory/` never duplicates or replaces them
- [x] **MEM-07**: Supplemental logs `FACTS.jsonl` and `VERIFIED_CASES.jsonl` exist and every record carries the full 11-field contract (memory_id, project_id, memory_type, content, source_ref, git_revision, verification_status, created_at, updated_at, scope, supersedes) with the 5-status vocabulary (CANDIDATE/VERIFIED/STALE/SUPERSEDED/INVALIDATED)
- [x] **MEM-08**: `.memory/INDEX.json` catalogs every memory record across all `.memory/*.jsonl` files, and `.memory/` structure matches brief §06 (`artifacts/`, `benchmarks/`, `checkpoints/` present)

### Context Optimization Skill — Phase 03

- [ ] **CTX-01**: Agent can classify a task (research / implement / debug / review / qa / checkpoint) and receive an adaptive token budget for it
- [ ] **CTX-02**: Agent loads a mandatory minimum context set (AGENTS.md rules, STATE.md, current PLAN.md) before acting on any task
- [ ] **CTX-03**: Agent can retrieve requirements by REQ-ID without loading the full planning history
- [ ] **CTX-04**: Agent can retrieve decisions by topic without loading the full decision log
- [ ] **CTX-05**: Agent can retrieve code at symbol level before falling back to whole-file reads
- [ ] **CTX-06**: Agent deduplicates overlapping context (same artifact referenced multiple ways) before sending to model
- [ ] **CTX-07**: Agent compresses tool outputs selectively — exit codes, error messages, failing assertions, security warnings, migration/SQL errors, test failures, owner decisions, acceptance criteria always preserved verbatim
- [ ] **CTX-08**: Large permitted tool outputs are referenced by external artifact path instead of inlined
- [ ] **CTX-09**: Skill validates checkpoint completeness before claiming a checkpoint is saved
- [ ] **CTX-10**: Skill is a reusable ZCode skill (registered, invocable) and does not load full codebase/planning history unless required

### Code Intelligence — Phase 04

- [ ] **CODE-01**: AgenticCodebase graph is compiled for xPay and queryable (symbol, impact, health)
- [ ] **CODE-02**: Retrieval follows priority: exact symbol → definition/reference → dependency graph → change impact → exact text → semantic → full-file inspection
- [ ] **CODE-03**: Index freshness is validated against current git revision; stale/missing index falls back to direct source inspection
- [ ] **CODE-04**: Integration uses installed capabilities only (acb/acb-mcp verified working, or explicitly reported unsupported)

### Token Optimization — Phase 05

- [ ] **TOK-01**: RTK rewrites supported CLI commands inside ZCode with exit codes and error messages preserved, OR is reported unsupported with evidence
- [ ] **TOK-02**: Headroom is integrated only after compatibility with ZCode runtime + model provider is proven; otherwise reported unsupported with evidence
- [ ] **TOK-03**: Prompt caching is used where the provider supports it (and usage is observable)
- [ ] **TOK-04**: Per-task token consumption (input, output, cached) is measurable across all agents including retries
- [ ] **TOK-05**: No fixed compression percentage is forced; protected content classes from CTX-07 are verifiably never compressed
- [ ] **TOK-06**: No credentials, API keys, or tokens are persisted in any memory artifact

### Checkpoint & Resume — Phase 06

- [ ] **CHK-01**: Pre-reset checkpoint captures STATE.md update, new decisions, completed/pending requirements, modified files + git revision, passing/failing tests, blockers, exact next action
- [ ] **CHK-02**: Checkpoint completeness is verified (checklist pass) before context reset is allowed
- [ ] **CHK-03**: Post-reset resume reloads mandatory rules, restores GSD state, retrieves relevant requirements/decisions, validates git revision, restores source references, and continues from last verified checkpoint
- [ ] **CHK-04**: Completed work is not restarted unnecessarily after resume

### QA — Phase 07

- [ ] **QA-01**: Session restart, context compaction, and full context reset are each tested with recorded evidence
- [ ] **QA-02**: Requirement retrieval, owner-decision recall, and business-invariant preservation are tested and pass
- [ ] **QA-03**: Stale-memory and contradictory-memory detection are tested and behave safely (stale never used as verified truth)
- [ ] **QA-04**: Failed tests survive checkpoint/resume unchanged
- [ ] **QA-05**: Baseline vs optimized benchmarks use identical workloads and report input/output/cached tokens, tokens per task, retrieval recall, repeated-work rate, resume success rate, QA regression rate
- [ ] **QA-06**: Secret-leakage prevention is tested (no secrets in memory artifacts)
- [ ] **QA-07**: All acceptance gates from the brief are demonstrably met before calling the initiative done

## v2 Requirements (deferred)

- [ ] **DEF-01**: context-mode upgrade 2.1.7 → 2.2.7 (after baseline token measurements captured)
- [ ] **DEF-02**: GSD automatic hooks (context-monitor/statusline) ported to ZCode hooks (only if skills prove insufficient — brief prefers existing capabilities)
- [ ] **DEF-03**: Prompt-cache measurement dashboards beyond `ctx-stats`/`rtk gain` (only if TOK-04 cannot be met otherwise)

## Out of Scope

- GoClaw usage — owner hard constraint
- Any additional agent orchestrator — owner hard constraint
- Replacing or duplicating GSD canonical artifacts with `.memory/` — supplemental only
- Deleting original evidence to reduce context — forbidden by owner
- Fixed-ratio output compression — forbidden; content-class preservation required
- Storing secrets in any memory file — forbidden (Phase 01 found live API keys in MCP config; they must never be copied)

## Traceability

### Milestone v1.1 (Platform Demo & UAT) — see ROADMAP.md Track C

| REQ range | Roadmap phase | Phase name |
|-----------|---------------|------------|
| ENV-01..03, UAT-01 | Phase 7 | UAT Framework & Staging |
| UAT-02..06 | Phase 8 | Core Money Path UAT |
| UAT-07..10 | Phase 9 | Extended Modules UAT |
| DOC-01..03 | Phase 10 | Thai Usage Docs |
| HELP-01..03 | Phase 11 | UI Help |

All 19 v1.1 requirements mapped exactly once.

### Milestone v1.0 (memory track)

| REQ range | Roadmap phase | Phase name |
|-----------|---------------|------------|
| MEM-01..08 | Phase 1 | GSD Persistent Memory |
| CTX-01..10 | Phase 2 | Context Optimization Skill |
| CODE-01..04 | Phase 3 | Code Intelligence |
| TOK-01..06 | Phase 4 | Token Optimization |
| CHK-01..04 | Phase 5 | Checkpoint & Resume |
| QA-01..07 | Phase 6 | QA & Acceptance |

All 39 v1 requirements mapped exactly once (see ROADMAP.md Coverage Validation).
