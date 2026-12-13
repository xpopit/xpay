# ZCode + GSD Token-Efficient Persistent Memory

## What This Is

An initiative to extend the existing ZCode + GSD development workflow so that total token
consumption drops measurably without losing project knowledge, requirements, owner
decisions, business invariants, task progress, or QA evidence. It is a meta-project
(tooling + workflow + memory layer) executed inside the xPay workspace, for the owner
running ZCode as the primary coding runtime.

## Core Value

Token savings must never cost correctness: no lost requirements, no lost owner decisions,
no skipped QA gates, no stale memory treated as verified truth — and every claim backed
by evidence.

## Current Milestone: none (v1.1 closed 2026-12-13 → next milestone via `/gsd:new-milestone`)

### Shipped: v1.1 Platform Demo & UAT (closed 2026-12-13)
Full entry, accomplishments and known gaps: [`MILESTONES.md`](MILESTONES.md) · archive: [`milestones/`](milestones/) · retrospective: [`RETROSPECTIVE.md`](RETROSPECTIVE.md)

Original goal:

**Goal:** demo/UAT ครบทุกส่วนของ xPay บน staging พร้อมสรุปการใช้งานภาษาไทย (docs + help ใน UI)

**Target features:**
- เช็คลิสต์ UAT ต่อโมดูลครบทั้งแพลตฟอร์ม: API, dashboard, pay page, simulator, webhook, refund, SDK/examples, connectors จริง, subscriptions, disputes, invoices, payouts, OIDC/MCP
- สรุปการใช้งานภาษาไทยใน `docs/` พร้อมดัชนีลิงก์
- Home = ภาพรวมภาษาไทย + ลิงก์คู่มือ; dashboard = ลิงก์ช่วยตามบริบทหน้า (Payments, Providers, Apps, Settings, …)
- Staging URL คงที่เป็นมาตรฐานให้ merchant เดินตามคู่มือเอง; owner รันเกตอัตโนมัติที่มีอยู่ด้วย
- v1 ไม่บังคับ automate ทุกเส้น — เช็คลิสต์มือครบ + smoke หลักที่มีอยู่พอ

**Key context:** owner สั่งให้ตัดสินใจเองไม่ต้องถามซ้ำ (2026-12-12) — เวอร์ชัน v1.1, ชื่อ Platform Demo & UAT, scope เต็ม repo, rules: staging + ไทยเป็นหลัก + home/dashboard ตามบทสนทนา 2026-12-12

## Requirements

### Validated

- ✓ Environment audit executed and recorded — Phase 01 (see `.planning/PHASE01-ENVIRONMENT-AUDIT.md`)
- ✓ context-mode 2.1.7 hooks + MCP operational on ZCode (setup PASS: parse, mcp, hook, hook-registered, hook-runs, hook-seen, skills) — Phase 00/01
- ✓ GSD 1.42.3 workflow available in ZCode via 93 registered `gsd-*` skills — Phase 01
- ✓ RTK 1.3.0 installed and proven (51,348 commands, 8.6M tokens saved, 52.3%) — Phase 01
- ✓ Node 24.23.0 + brew kegs (node@24, python@3.14, rtk) restored; zcode CLI 0.18.3, Headroom 0.27.0 runnable — Phase 00/01
- ✓ AgenticCodebase `acb`/`acb-mcp` 0.1.4 binaries present — Phase 01 (presence only; integration is Active)

### Active

- [ ] R1 GSD canonical artifacts exist and stay authoritative: PROJECT.md, REQUIREMENTS.md, ROADMAP.md, STATE.md, CONTEXT.md, PLAN.md, SUMMARY.md, VERIFICATION.md (Phase 02)
- [ ] R2 Supplemental `.memory/` layer (DECISIONS.jsonl, INVARIANTS.md, LESSONS.jsonl, ERROR_INDEX.jsonl, context-policy.yaml) with source ref + verification status + timestamp + revision on every record (Phase 02)
- [ ] R3 Reusable ZCode context-optimization skill implementing the brief's 10 capabilities (task classification, adaptive budgeting, mandatory loading, requirement/decision/symbol retrieval, dedup, selective compression, external artifact refs, checkpoint validation) (Phase 03)
- [ ] R4 AgenticCodebase integrated per retrieval priority (symbol → def/ref → deps → impact → text → semantic → full file), index validated against git revision, fallback to source inspection (Phase 04)
- [ ] R5 RTK wired for supported CLI commands in ZCode; Headroom integrated only if proven compatible; prompt caching used where supported; per-task token measurement (Phase 05)
- [ ] R6 Checkpoint/resume procedure: pre-reset STATE.md + decisions + requirements + files/revision + tests + blockers + next action; post-reset restore and resume without redoing completed work (Phase 06)
- [ ] R7 QA suite: restart, compaction, reset, requirement/decision recall, invariant preservation, stale/contradictory memory detection, failed-test preservation, resume, token regression, secret-leakage — with baseline vs optimized benchmarks (Phase 07)

### Out of Scope

- GoClaw — excluded by owner hard constraint (never use)
- Another agent orchestrator — excluded; ZCode + GSD only
- Replacing/duplicating GSD artifacts or workflows — supplemental `.memory/` only where GSD lacks functionality
- Deleting original evidence for context size — forbidden; store externally instead
- Fixed compression percentage — forbidden; preserve exit codes, error messages, failing assertions, security/migration/SQL errors, test failures
- Persisting secrets in memory — forbidden (config already contains API keys; never copy them)

## Context

- **Audit evidence**: `.planning/PHASE01-ENVIRONMENT-AUDIT.md` (2026-12-06, rev `a53be7c`) — component matrix, MCP inventory, duplicate-functionality analysis, capability matrix, blockers.
- **Environment quirks found**: Homebrew dangling kegs (repaired); context-mode hook required Node ≥24.15 (repaired, guard patch pending revert after restart); GSD automatic hooks and RTK hook rewriting are Claude-Code-only — ZCode path is skills (GSD) + hooks (context-mode); RTK↔ZCode bridge unproven; Headroom compatibility unproven; acb has no graph and is not registered.
- **Workspace**: xPay repo (`a53be7c`, brownfield) with `.planning/codebase/` map already committed.
- **Idea document**: `.planning/IDEA-token-efficient-memory.md` (owner brief verbatim).

## Constraints

- **Runtime**: ZCode only (app 4.1.2 / CLI 0.18.3) — no GoClaw, no new orchestrator.
- **Workflow**: GSD is the sole project-state manager; `.planning/` artifacts canonical, `.memory/` supplemental — load per `.memory/context-policy.yaml` task classes; only VERIFIED memory records are established fact (CANDIDATE/STALE/SUPERSEDED/INVALIDATED never treated as truth).
- **Correctness**: Never sacrifice correctness for token savings; never claim success without evidence (owner hard constraints).
- **Security**: Never persist credentials/API keys/tokens in memory; preserve security warnings verbatim.
- **Execution policy**: AUDIT → PLAN → IMPLEMENT → UNIT TEST → INTEGRATION TEST → MEMORY TEST → TOKEN BENCHMARK → VERIFY; FAIL → STOP → ROOT CAUSE → FIX → RERUN.
- **Sequencing**: Owner chose Standard granularity, **Parallel plan execution**, Plan-check + Verifier workflow (research off — audit covers discovery); model profile = inherit (ZCode has no Sonnet/Opus).

## Key Decisions

| Decision | Rationale | Outcome |
|----------|-----------|---------|
| GSD executed via 93 `gsd-*` skills in ZCode (not GSD's Claude hooks) | Audit: GSD hooks wired only in `~/.claude/settings.json`; skills are the supported ZCode path | ✓ Good (Phase 01) |
| Repair environment before auditing (Node/brew/context-mode) | Shell and file tools were fully blocked; no audit possible otherwise | ✓ Good (Phase 00) |
| Supplemental `.memory/` sits on top of GSD artifacts, never replaces them | Owner constraint: no duplication, no replacement | — Pending |
| RTK integration gated on proving a ZCode hook bridge | No native `zcode` processor; install status ≠ working integration | — Pending (Phase 05) |
| Headroom integration gated on provider-compatibility proof | Owner: "only when compatible with the ZCode runtime and model provider" | — Pending (Phase 05) |
| Research workflow disabled; plan-check + verifier enabled | Phase 01 audit already covers discovery; brief mandates QA gates | ✓ Good |
| Parallel plan execution enabled | Owner explicitly chose Parallel over Sequential | — Pending |
| Milestone v1.1 = Platform Demo & UAT, scope เต็ม repo | Owner ตอบ 3,3 (owner+merchant / ทุกโมดูล) และ 1,1 (เช็คลิสต์+docs/UI, ไทย) แล้วสั่ง "ทำให้เสร็จ ไม่ต้องถามเยอะ" | ✓ Shipped 2026-12-13 (19/19) |
| ไม่บังคับ automate ทุกเส้นใน v1 | Owner เลือกเช็คลิสต์รันมือ + smoke ที่มีอยู่ (ตอบ 1) | — Pending |

## Evolution

This document evolves at phase transitions and milestone boundaries.

**After each phase transition** (via `/gsd-transition`):
1. Requirements invalidated? → Move to Out of Scope with reason
2. Requirements validated? → Move to Validated with phase reference
3. New requirements emerged? → Add to Active
4. Decisions to log? → Add to Key Decisions
5. "What This Is" still accurate? → Update if drifted

**After each milestone** (via `/gsd:complete-milestone`):
1. Full review of all sections
2. Core Value check — still the right priority?
3. Audit Out of Scope — reasons still valid?
4. Update Context with current state

---
*Last updated: 2026-12-13 after closing milestone v1.1 (Platform Demo & UAT)*

---

Last updated: 2026-12-13
Last phase completed: 11 (milestone v1.1 closed — 19/19 requirements, see MILESTONES.md)
Validation status: Phases 7–11 each validated via their `*-VERIFICATION.md` (real command+exit tables); milestone aggregate in `milestones/v1.1-SUMMARY.md`; independent audit in `milestones/v1.1-AUDIT.md` (13/19 at audit time, remaining 6 closed 2026-12-13 with evidence). Known gaps acknowledged in MILESTONES.md (agent-run UAT-06 per owner decision, coverage re-run pending, D01–D08 out of scope).
