# Phase 1: GSD Persistent Memory - Discussion Log

> **Audit trail only.** Do not use as input to planning, research, or execution agents.
> Decisions are captured in CONTEXT.md — this log preserves the alternatives considered.

**Date:** 2026-12-06
**Phase:** 1-GSD Persistent Memory
**Mode:** --auto (no user prompts; Claude selected the recommended option for every question — each selection logged below for owner audit)
**Areas discussed:** Record schema shape, Revision stamping, INVARIANTS.md layout, context-policy.yaml tiers, Seeding scope, Test mechanism

---

## Record schema shape

| Option | Description | Selected |
|--------|-------------|----------|
| Shared envelope + type-specific payload | One parser/validator; common provenance fields, `payload` per kind | ✓ |
| Per-file schemas | Each JSONL defines its own fields | |

**User's choice:** [auto] Shared envelope + type-specific payload (recommended default)
**Notes:** Directly serves the brief's "source reference, verification status, timestamp, revision" testability requirement (MEM-01/03/04).

## Revision stamping

| Option | Description | Selected |
|--------|-------------|----------|
| Git short hash (7) + ISO-8601 UTC | Compact, greppable, works with staleness checks | ✓ |
| Full 40-char hash | Verbose, no added value for staleness | |
| No revision (timestamp only) | Fails MEM-01 requirement | |

**User's choice:** [auto] Git short hash (7) + ISO-8601 UTC (recommended default)
**Notes:** Fallback literal `pre-git` when git unavailable so records are never dropped.

## INVARIANTS.md layout

| Option | Description | Selected |
|--------|-------------|----------|
| Numbered structured entries + never-compress marker | INV-NN with provenance fields; owner hard constraints first | ✓ |
| Free-prose list | Not machine-checkable | |

**User's choice:** [auto] Numbered structured entries (recommended default)
**Notes:** Header declares invariants protected — Phase 2 compression tests assert byte-for-byte pass-through.

## context-policy.yaml tiers

| Option | Description | Selected |
|--------|-------------|----------|
| 6 task classes with budget + mandatory-load + retrieval-depth | Matches brief's task classification; budgets calibrated in Phase 6 | ✓ |
| Single global budget | Fails CTX-01 adaptive budgeting | |
| Per-REQ-ID budgets | Over-engineered for v1 | |

**User's choice:** [auto] 6 task classes (research/implement/debug/review/qa/checkpoint) (recommended default)
**Notes:** No fixed compression ratio anywhere in the file (owner constraint).

## Seeding scope

| Option | Description | Selected |
|--------|-------------|----------|
| Evidence-only seed (audit + PROJECT.md decisions + 2 error incidents) | Every seed record has a real source; nothing speculative | ✓ |
| Blank logs (start empty) | Loses Phase 01 value immediately | |
| Full audit prose copied in | Duplicates `.planning/` (forbidden) | |

**User's choice:** [auto] Evidence-only seed (recommended default)
**Notes:** `verification: verified` only where Phase 01 recorded evidence; otherwise `unverified`.

## Test mechanism

| Option | Description | Selected |
|--------|-------------|----------|
| Go test package `internal/memorycheck` + `make test-memory` | Repo convention, runs with existing CI | ✓ |
| Shell/python ad-hoc script | Outside repo test conventions | |

**User's choice:** [auto] Go test package (recommended default)
**Notes:** Three tests: JSONL envelope/enum, YAML parse/class keys, secrets regex scan.

---

## Claude's Discretion

- JSON field ordering, id generation scheme, ERROR_INDEX field placement
- SUMMARY/VERIFICATION seed headers vs empty-until-use (must exist per MEM-06)
- Whether `test-memory` joins `make test-critical` (Phase 6 decides)

## Deferred Ideas

None raised during auto discussion.
