# Project Context

**Gathered:** 2026-12-06
**Status:** Seeded — filled by later GSD workflows

<domain>
## Project Boundary

ZCode + GSD token-efficient persistent-memory initiative: extend the existing ZCode + GSD
development workflow so total token consumption drops measurably without losing project
knowledge, requirements, owner decisions, business invariants, task progress, or QA
evidence. Canonical project state lives in `.planning/` (the 8 GSD canonical artifacts);
supplemental memory lives in `.memory/` and never duplicates or replaces it.

</domain>

<decisions>
## Implementation Decisions

Owner decisions live in `.planning/PROJECT.md` §Key Decisions. Phase implementation
decisions live in `.planning/phases/01-gsd-persistent-memory/01-CONTEXT.md` (D-01..D-10
plus the 2026-12-06 owner-full-brief addendum). This file points at them; it does not
copy their text.

</decisions>

<canonical_refs>
## Canonical References

**Downstream agents MUST read these before planning or implementing.**

### Scope & requirements
- `.planning/BRIEF-full-zcode-gsd-persistent-memory.md` — primary source of truth (owner's full 23-section brief)
- `.planning/PROJECT.md` — What This Is, Core Value, Constraints, Key Decisions
- `.planning/REQUIREMENTS.md` — requirement inventory (MEM-01..REQ-*)
- `.planning/ROADMAP.md` — phases 1–6, plan inventory, waves
- `.planning/STATE.md` — current GSD position

### Evidence & history
- `.planning/IDEA-token-efficient-memory.md` — condensed brief, historical (superseded by BRIEF-full where they differ)
- `.planning/PHASE01-ENVIRONMENT-AUDIT.md` — Phase 01 environment audit evidence

### Phase Contexts
- `.planning/phases/01-gsd-persistent-memory/01-CONTEXT.md` — Phase 1 decisions (D-01..D-10 + 2026-12-06 addendum)

</canonical_refs>

<code_context>
## Existing Code Insights

- `.planning/codebase/` — committed codebase map docs; start here for product-code questions.
- This phase adds no product code — it is a tooling + workflow + memory-layer initiative.

</code_context>

<specifics>
## Specific Ideas

- The brief §06 `.memory/` filenames (INDEX.json, INVARIANTS.md, DECISIONS.jsonl, FACTS.jsonl,
  LESSONS.jsonl, ERROR_INDEX.jsonl, VERIFIED_CASES.jsonl, context-policy.yaml) are fixed —
  not renameable (owner constraint).

</specifics>

<deferred>
## Deferred Ideas

- DEF-01: context-mode upgrade 2.1.7 → 2.2.7 (after baseline token measurements captured)
- DEF-02: GSD automatic hooks ported to ZCode hooks (only if skills prove insufficient)
- DEF-03: prompt-cache measurement dashboards beyond `ctx-stats`/`rtk gain`

</deferred>

---

*Project context seeded: 2026-12-06*
