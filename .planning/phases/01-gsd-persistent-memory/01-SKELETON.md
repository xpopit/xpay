# Walking Skeleton — ZCode + GSD Token-Efficient Persistent Memory

**Phase:** 1
**Generated:** 2026-12-06
**Revised:** 2026-12-06 (owner full brief adopted — `.planning/BRIEF-full-zcode-gsd-persistent-memory.md`)
**Mode:** mvp (MVP mode ON)

## Capability Proven End-to-End

The owner can open `.memory/` and read seeded DECISIONS/FACTS/LESSONS/ERROR_INDEX/VERIFIED_CASES records that each carry the full brief §06 11-field contract (memory_id, project_id, memory_type, content, source_ref, git_revision, verification_status, created_at, updated_at, scope, supersedes); `make test-memory` (`go test ./internal/memorycheck/...`) proves the record contract, the brief §09 context-policy with 6 task classes and 10 workflow rules, INDEX.json coverage, and a zero-secrets scan; and all 8 GSD canonical artifacts exist under `.planning/` with `.memory/` never duplicating or replacing them.

## Architectural Decisions

| Decision | Choice | Rationale |
|---|---|---|
| Record schema | Flat 11-field record — `memory_id`, `project_id`, `memory_type`, `content`, `source_ref`, `git_revision`, `verification_status`, `created_at`, `updated_at`, `scope`, `supersedes` | D-08 (brief §06, supersedes the D-01 envelope): one contract across all five logs; `supersedes` preserves history |
| Verification vocabulary | Closed enum `CANDIDATE \| VERIFIED \| STALE \| SUPERSEDED \| INVALIDATED` | D-09 (brief §06, supersedes D-02): only VERIFIED is established fact; promotion flow CANDIDATE→VERIFIED (brief §13) |
| Revision stamping | `git rev-parse --short=7 HEAD` + ISO-8601 UTC; literal `pre-git` fallback | D-03: age-based staleness works even without a hash match |
| INVARIANTS.md | Numbered `INV-NN` entries with provenance; first section `## Never compress or drop`; header declares byte-for-byte pass-through | D-04: Phase 2 compression must protect these verbatim |
| Context policy | Brief §09 yaml (budgets small_task..full_audit, protected, compression with `fixed_compression_ratio: false`, checkpoint, retrieval, qa) + 6 task classes + exactly 10 workflow_rules encoding the owner's context table | D-05 extended: budgets are Phase 6 calibration inputs; workflow rules wire Source Code→acb, CLI→RTK, history→STATE, REQ-ID, error-only logs, memory RAG, checkpoint, resume, skill reuse, prompt caching |
| Seeding | Evidence-only from `.planning/PHASE01-ENVIRONMENT-AUDIT.md`, `.planning/PROJECT.md` Key Decisions, and the adopted full brief | D-06: VERIFIED only where evidence exists |
| Tests | Go package `internal/memorycheck/` reading `../../.memory/`; four tests (records, policy, index, secrets); `make test-memory` | D-07 extended: repo convention (Go tests next to code), runs under existing `go test` |
| Canonical state | 8 root `.planning/` artifacts; the four missing ones (CONTEXT/PLAN/SUMMARY/VERIFICATION) initialized from GSD templates as seed headers; CLAUDE.md Workflow bullet points at `.memory/context-policy.yaml` | MEM-06: `.memory/` is supplemental only — never duplicates or replaces `.planning/` |

## Skeleton Slice Delivered in Phase 1

- [x] `.memory/` brief §06 tree — five seeded JSONL logs + INVARIANTS.md + INDEX.json + context-policy.yaml + artifacts/benchmarks/checkpoints (plan 01-01)
- [x] Root GSD canonical artifacts CONTEXT/PLAN/SUMMARY/VERIFICATION initialized + CLAUDE.md/PROJECT.md `.memory/` pointer (plan 01-02)
- [x] Four Go tests + `make test-memory` green over the seeded data (plan 01-03)

## Out of Scope (Deferred to Later Slices)

- Context-optimization skill — task classification, budgets, retrieval, dedup, selective compression (Phase 2)
- AgenticCodebase symbol/impact retrieval + git-revision freshness (Phase 3)
- RTK/Headroom wiring, per-task token measurement, benchmarks (Phase 4)
- Checkpoint/resume procedure and end-to-end reset test (Phase 5)
- Full QA matrix (brief §18 MEMORY-001..025), recall/stale/secret tests beyond the memorycheck gates, acceptance-gate sign-off (Phase 6)
- Brief §20 docs/ai/* deliverables and §15 multi-agent task/result packages — roadmap gap to be scheduled (see REQUIREMENTS notes)
- DEF-01 context-mode 2.2.7 upgrade, DEF-02 GSD auto-hook port, DEF-03 prompt-cache dashboards (deferred per REQUIREMENTS.md)

## Subsequent Slice Plan

Each later phase adds one vertical slice on top of this skeleton without altering its schema or canonical-artifact decisions:

- Phase 2: ZCode skill consuming `context-policy.yaml` (§09 keys, task_classes, workflow_rules stay stable) + requirement/decision/symbol retrieval, dedup, selective compression with byte-for-byte invariant pass-through
- Phase 3: `acb` graph compile + retrieval priority with revision freshness against the same `git_revision` vocabulary
- Phase 4: token/measurement records appended under the same 11-field contract; secrets scan extended to benchmark artifacts
- Phase 5: checkpoint/resume validating `.memory/` provenance and `.planning/` state against current HEAD
- Phase 6: recall, stale/superseded/invalidated, failed-test-preservation and token benchmarks; VERIFICATION.md acceptance gates flipped from pending to evidence-backed green
