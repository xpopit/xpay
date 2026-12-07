# Phase 1: GSD Persistent Memory - Context

**Gathered:** 2026-12-06
**Status:** Ready for planning
**Mode:** --auto (all gray areas selected; recommended option chosen for each — logged inline)

<domain>
## Phase Boundary

This phase delivers the supplemental `.memory/` layer (DECISIONS.jsonl, INVARIANTS.md,
LESSONS.jsonl, ERROR_INDEX.jsonl, context-policy.yaml) with a strict record schema
(source reference, verification status, timestamp, project revision), seeds it from the
completed Phase 01 audit, initializes the four missing GSD canonical artifacts
(CONTEXT.md, PLAN.md, SUMMARY.md, VERIFICATION.md) from GSD templates, and proves all of
it with unit tests (schema validation, YAML parse, no-secrets scan). It does NOT build
the context-optimization skill (Phase 2), wire RTK/Headroom (Phase 4), or benchmark
tokens (Phase 6).

</domain>

<decisions>
## Implementation Decisions

### Record schema shape
- `[auto] Record schema — Q: "One shared envelope or per-file schemas for the three JSONL logs?" → Selected: "Shared envelope + type-specific payload" (recommended default)`
- **D-01:** Every JSONL line is one JSON object with a **shared envelope**: `id`, `kind` (`decision|lesson|error`), `timestamp` (ISO-8601 UTC), `revision` (git short hash), `source` (file:line or artifact path), `verification` (see D-02), plus a `payload` object holding kind-specific fields. One parser, one validator for all three logs.
- **D-02:** Verification vocabulary is a closed enum: `verified | unverified | stale | contradicted`. `stale` = revision no longer matches HEAD or source moved; `contradicted` = a later record disputes it. Downstream consumers must refuse to treat `stale`/`contradicted` as truth (brief acceptance gate).

### Revision stamping
- `[auto] Revision stamp — Q: "Full hash, short hash, or none?" → Selected: "Git short hash (7) + ISO-8601 UTC timestamp" (recommended default)`
- **D-03:** `revision` = `git rev-parse --short=7 HEAD` at record time; if git is unavailable, literal `pre-git`. Timestamp is always present so age-based staleness works even without a hash match.

### INVARIANTS.md layout
- `[auto] Invariants layout — Q: "Free prose or structured entries?" → Selected: "Numbered structured entries with never-compress marker" (recommended default)`
- **D-04:** INVARIANTS.md lists numbered invariants (`INV-NN`), each with: statement, source ref, verification status, timestamp, revision — same provenance fields as JSONL. Owner hard constraints from the brief go first under `## Never compress or drop` (security constraints, acceptance gates, exit-code/error preservation classes). File header states: invariants are protected content — Phase 2 compression must pass them through byte-for-byte.

### context-policy.yaml shape
- `[auto] Policy tiers — Q: "What task classes and budgets?" → Selected: "6 task classes with budget tokens + mandatory-load list" (recommended default)`
- **D-05:** Six classes — `research`, `implement`, `debug`, `review`, `qa`, `checkpoint` — each with `budget_tokens` (soft cap for retrieved context), `mandatory_load` (paths loaded before acting, e.g. STATE.md + current PLAN.md + AGENTS.md), and `retrieval_depth` (which layers from the brief's priority list apply). Budgets are starting values to be calibrated in Phase 6 benchmarks — no fixed compression ratio anywhere in the file.

### Seeding scope
- `[auto] Seed scope — Q: "Seed from audit findings or only decisions?" → Selected: "Seed DECISIONS from PROJECT.md Key Decisions + Phase 00/01; LESSONS from env repairs; ERROR_INDEX from NODE_TOO_OLD + dangling-keg incidents" (recommended default)`
- **D-06:** Seed records are exactly the already-evidenced items (each `source` points at `.planning/PHASE01-ENVIRONMENT-AUDIT.md`, `PROJECT.md`, or hook-errors.log). Nothing speculative is seeded; everything carries `verification: verified` only where Phase 01 recorded evidence, otherwise `unverified`.

### Test mechanism
- `[auto] Validation tests — Q: "How are schema/YAML/no-secrets enforced?" → Selected: "Go test package with repo-relative readers + Makefile target" (recommended default)`
- **D-07:** Tests live in `internal/memorycheck/` (Go, repo convention, runs under `go test`), reading `../../.memory/` from the package dir; three test funcs: JSONL envelope+enum validation, context-policy.yaml parse + class-key validation, secrets regex scan (sk-, apikey_, AKIA, ghp_, gho_, xox, Bearer, password=, `-----BEGIN .* PRIVATE KEY`) across all `.memory/*`. Wired as `make test-memory` and included in `make test-critical` consideration later (Phase 6 decides).

### Claude's Discretion
- Exact JSON field ordering, id generation (ULID vs short slug), and whether ERROR_INDEX reuses `payload.error_class` vs top-level field — planner may choose.
- Whether SUMMARY/VERIFICATION stay template-empty until first use or get seed headers — planner may choose (must exist per MEM-06).

</decisions>

<canonical_refs>
## Canonical References

**Downstream agents MUST read these before planning or implementing.**

### Scope & requirements
- `.planning/IDEA-token-efficient-memory.md` — owner brief (verbatim); hard constraints live here
- `.planning/REQUIREMENTS.md` — MEM-01..MEM-06 are this phase's scope; REQ-IDs referenced in PLAN
- `.planning/ROADMAP.md` §Phase 1 — goal, success criteria, plan list (01-01..01-03)
- `.planning/PROJECT.md` — Core Value, Constraints, Key Decisions (seed source for DECISIONS.jsonl)

### Evidence & environment
- `.planning/PHASE01-ENVIRONMENT-AUDIT.md` — seed source for LESSONS/ERROR_INDEX; env facts (RTK/GSD wiring gaps, context-mode repair)
- `CLAUDE.md` — GSD workflow enforcement + generated project/stack context

### GSD canonicality rules
- `~/.claude/get-shit-done/templates/state.md` — STATE.md structure (already initialized)
- `~/.claude/get-shit-done/templates/context.md` (root template) — CONTEXT/PLAN/SUMMARY/VERIFICATION template shapes for plan 01-02

</canonical_refs>

<code_context>
## Existing Code Insights

### Reusable Assets
- `internal/` Go package layout + `*_test.go` convention — memorycheck tests follow it
- `Makefile` test targets (`test`, `test-critical`) — `test-memory` plugs in beside them
- `.planning/codebase/*` — not directly used (this phase adds no product code)

### Established Patterns
- Repo AGENTS.md: configured git identity, no AI attribution trailers (GSD commit helper already complies)
- GSD phase dir convention: `.planning/phases/01-gsd-persistent-memory/` (created in write_context)

### Integration Points
- `.memory/` sits at repo root beside `.planning/`; never imported by product code — tooling/tests only
- Phase 2 skill will consume `context-policy.yaml` (keep keys stable and documented)

</code_context>

<specifics>
## Specific Ideas

- Owner brief's five `.memory/` filenames are fixed — do not rename or merge files.
- "Every memory record must include a source reference, verification status, timestamp, and applicable project revision" — literal, testable, enforced by D-01/tests.

</specifics>

<deferred>
## Deferred Ideas

None — discussion stayed within phase scope (auto mode, single pass).

</deferred>

---

## Addendum — Owner full brief adopted (2026-12-06)

During plan-phase the owner pasted the **full 23-section brief** and chose
"ยึด paste ใหม่เป็นหลัก" (full brief is primary). It is stored verbatim at
`.planning/BRIEF-full-zcode-gsd-persistent-memory.md` and supersedes the
condensed `IDEA-token-efficient-memory.md` where they differ. Effects on the
decisions above:

- **D-01 SUPERSEDED by D-08:** records use the brief §06 flat 11-field
  contract (`memory_id`, `project_id`, `memory_type`, `content`,
  `source_ref`, `git_revision`, `verification_status`, `created_at`,
  `updated_at`, `scope`, `supersedes`) — not the shared envelope + payload.
- **D-02 SUPERSEDED by D-09:** status vocabulary is the brief §06 closed set
  `CANDIDATE | VERIFIED | STALE | SUPERSEDED | INVALIDATED`. The D-02
  safety rule survives inside D-09: only `VERIFIED` may be treated as
  established fact; `STALE`/`SUPERSEDED`/`INVALIDATED` must never be used as
  truth.
- **D-05 EXTENDED (not replaced):** `context-policy.yaml` adopts the brief
  §09 yaml shape verbatim (`version`, `runtime`, `budgets` size keys
  `small_task..full_audit`, `protected`, `compression`,
  `checkpoint`, `retrieval`, `qa`) **plus** a `task_classes` section keeping
  the 6 classes (`research|implement|debug|review|qa|checkpoint`) with
  `mandatory_load` + `retrieval_depth`, and a `workflow_rules` section
  encoding the owner's 10-row context workflow table. Budgets remain soft
  calibration targets for Phase 6.
- **D-06/D-07 UNCHANGED** — seed only evidenced items; Go tests in
  `internal/memorycheck/` extended to the new record contract and the extra
  files.

**New decisions:**
- **D-08:** Every JSONL record (`DECISIONS`, `FACTS`, `LESSONS`,
  `ERROR_INDEX`, `VERIFIED_CASES`) carries the 11 fields of brief §06;
  `INDEX.json` catalogs all records; structure matches brief §06 proposed
  tree (`artifacts/`, `benchmarks/`, `checkpoints/` included).
- **D-09:** Status enum = brief §06 five values; promotion flow
  `CANDIDATE → VERIFIED` (brief §13) recorded in `payload`-free flat field
  `verification_status`; `supersedes` preserves history — never silently
  overwrite (brief §06).
- **D-10:** Phase 1 scope now also covers `INDEX.json`, `FACTS.jsonl`,
  `VERIFIED_CASES.jsonl`, `benchmarks/`, `checkpoints/` (REQUIREMENTS
  MEM-07/MEM-08 added); docs/ai/* deliverables and the MEMORY-001..025 test
  matrix belong to later phases (roadmap gap noted).

---

*Phase: 1-GSD Persistent Memory*
*Context gathered: 2026-12-06*
*Addendum: 2026-12-06 (owner full brief)*
