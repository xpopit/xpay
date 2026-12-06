# Memory Invariants

This file holds owner hard constraints. These invariants are protected content: Phase 2
compression must pass them through byte-for-byte, never summarizing, rewording, or dropping
any entry below.

## Never compress or drop

### INV-01
Statement: Never persist credentials, API keys, access tokens, or other secret material in any memory artifact.
Source: .planning/BRIEF-full-zcode-gsd-persistent-memory.md §13
Verification: VERIFIED
Timestamp: 2026-12-06T00:00:00Z
Revision: 0b763e8

### INV-02
Statement: Never delete original evidence to reduce context size; store or reference it externally instead.
Source: .planning/BRIEF-full-zcode-gsd-persistent-memory.md §03
Verification: VERIFIED
Timestamp: 2026-12-06T00:00:00Z
Revision: 0b763e8

### INV-03
Statement: Never sacrifice correctness for token savings — no lost requirements, decisions, or QA gates for a smaller context.
Source: .planning/BRIEF-full-zcode-gsd-persistent-memory.md §03 and .planning/PROJECT.md §Core Value
Verification: VERIFIED
Timestamp: 2026-12-06T00:00:00Z
Revision: 0b763e8

### INV-04
Statement: Never claim successful execution, passing tests, or a completed fix without verifiable evidence.
Source: .planning/BRIEF-full-zcode-gsd-persistent-memory.md §03
Verification: VERIFIED
Timestamp: 2026-12-06T00:00:00Z
Revision: 0b763e8

### INV-05
Statement: Preserve verbatim exit codes, error messages, failing assertions, security warnings, migration and SQL errors, test failures, owner decisions, and acceptance criteria.
Source: .planning/BRIEF-full-zcode-gsd-persistent-memory.md §11
Verification: VERIFIED
Timestamp: 2026-12-06T00:00:00Z
Revision: 0b763e8

### INV-06
Statement: No fixed compression ratio is allowed — content-class preservation rules instead, and fixed_compression_ratio stays false in context-policy.yaml.
Source: .planning/BRIEF-full-zcode-gsd-persistent-memory.md §09 and §12
Verification: VERIFIED
Timestamp: 2026-12-06T00:00:00Z
Revision: 0b763e8

### INV-07
Statement: The .memory/ layer never duplicates or replaces .planning/ canonical artifacts; it is supplemental only.
Source: .planning/BRIEF-full-zcode-gsd-persistent-memory.md §06 and .planning/PROJECT.md §Constraints
Verification: VERIFIED
Timestamp: 2026-12-06T00:00:00Z
Revision: 0b763e8

### INV-08
Statement: Only VERIFIED memory may be treated as established fact; STALE, SUPERSEDED, INVALIDATED, and CANDIDATE records must never be used as truth.
Source: .planning/BRIEF-full-zcode-gsd-persistent-memory.md §06 and .planning/phases/01-gsd-persistent-memory/01-CONTEXT.md §Addendum D-09
Verification: VERIFIED
Timestamp: 2026-12-06T00:00:00Z
Revision: 0b763e8

### INV-09
Statement: Resume may only trust a checkpoint after re-validating its recorded git revision against the current checkout; an unvalidated checkpoint is a candidate, never established state.
Source: .planning/BRIEF-full-zcode-gsd-persistent-memory.md §14
Verification: VERIFIED
Timestamp: 2026-12-06T17:25:11Z
Revision: 9f03c23
