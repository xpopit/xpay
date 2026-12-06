# Roadmap: ZCode + GSD Token-Efficient Persistent Memory

## Overview

Turn the owner's brief into a working token-efficient workflow: first lock down GSD
canonical state plus a supplemental `.memory/` layer, then build the reusable context
optimization skill, wire code intelligence (AgenticCodebase) and token optimization
(RTK/Headroom) behind proven-or-declared-unsupported gates, add checkpoint/resume, and
finish with benchmarked QA against every acceptance gate. Phase 01 (environment audit)
is already delivered as pre-work (`.planning/PHASE01-ENVIRONMENT-AUDIT.md`).

## Phases

**Phase Numbering:**
- Integer phases (1, 2, 3): Planned milestone work
- Decimal phases (2.1, 2.2): Urgent insertions (marked with INSERTED)

- [ ] **Phase 1: GSD Persistent Memory** - Canonical GSD artifacts + supplemental `.memory/` layer
- [ ] **Phase 2: Context Optimization Skill** - Reusable ZCode skill with the brief's 10 capabilities
- [ ] **Phase 3: Code Intelligence** - AgenticCodebase integration with freshness-validated retrieval priority
- [ ] **Phase 4: Token Optimization** - RTK/Headroom proven-or-unsupported + per-task measurement
- [ ] **Phase 5: Checkpoint & Resume** - Verified pre-reset checkpoints and post-reset resume
- [ ] **Phase 6: QA & Acceptance** - Full test matrix, benchmarks, acceptance-gate review

## Phase Details

### Phase 1: GSD Persistent Memory
**Goal:** Owner can trust GSD artifacts as canonical state and query supplemental memory records that always carry source, verification status, timestamp, and revision
**Mode:** mvp
**Depends on**: Nothing (first phase — Phase 01 audit delivered as pre-work)
**Requirements**: [MEM-01, MEM-02, MEM-03, MEM-04, MEM-05, MEM-06, MEM-07, MEM-08]
**Success Criteria** (what must be TRUE):
  1. Every `.memory/` record (DECISIONS/FACTS/LESSONS/ERROR_INDEX/VERIFIED_CASES) parses with the full 11-field contract and a valid 5-status verification value (brief §06)
  2. `.memory/INVARIANTS.md` exists with owner hard constraints marked as never-compress
  3. `.memory/context-policy.yaml` parses as valid YAML with brief §09 shape + 6 task classes + 10 workflow rules
  4. All 8 GSD canonical artifacts exist; none is duplicated by `.memory/`; `INDEX.json` catalogs all records; `artifacts/`, `benchmarks/`, `checkpoints/` present
  5. A secrets scan of `.memory/` finds zero credentials/API keys/tokens
**Plans**: 3 plans

Plans:
**Wave 0** *(01-01 and 01-02 are disjoint — parallel-safe)*
- [ ] 01-01: Create full `.memory/` structure (brief §06) with 11-field record schema, seeds from Phase 01 audit, context-policy per brief §09 + workflow rules
- [ ] 01-02: Initialize missing GSD canonical artifacts (SUMMARY.md, VERIFICATION.md) from templates + CLAUDE.md supplemental-memory pointer
**Wave 1** *(blocked on Wave 0 completion)*
- [ ] 01-03: Unit tests: 11-field record schema + 5-status enum, YAML parse, INDEX coverage, no-secrets scan

Cross-cutting constraints: brief §06 record contract and §09 policy shape must stay stable across all three plans; no secrets in any `.memory/` artifact; `.planning/` evidence files read-only during execution.

### Phase 2: Context Optimization Skill
**Goal:** Agent can classify tasks, budget tokens, load mandatory context, and retrieve requirements/decisions/symbols without loading full history
**Mode:** mvp
**Depends on**: Phase 1
**Requirements**: [CTX-01, CTX-02, CTX-03, CTX-04, CTX-05, CTX-06, CTX-07, CTX-08, CTX-09, CTX-10]
**Success Criteria** (what must be TRUE):
  1. Skill is registered and invocable in ZCode; classifying a task returns a budget from context-policy.yaml
  2. REQ-ID and decision-topic lookups return only matching records (no full-history load)
  3. Protected content classes survive a compression test byte-for-byte
  4. Dedup test: the same artifact referenced 3 ways is emitted once
  5. Checkpoint validation refuses to report success when any required field is missing
**Plans**: 3 plans

Plans:
- [ ] 02-01: Skill skeleton — task classification, adaptive budgeting, mandatory context loading
- [ ] 02-02: Retrieval layers — requirement, decision, symbol + dedup + external artifact references
- [ ] 02-03: Selective compression + checkpoint validation + integration tests

### Phase 3: Code Intelligence
**Goal:** Agent retrieves code by symbol/impact through AgenticCodebase with git-revision freshness checks and source-inspection fallback
**Mode:** mvp
**Depends on**: Phase 2
**Requirements**: [CODE-01, CODE-02, CODE-03, CODE-04]
**Success Criteria** (what must be TRUE):
  1. `.acb` graph compiles for xPay and `acb query` returns symbol + impact results
  2. Documented retrieval priority is followed in at least one end-to-end test (symbol before file read)
  3. Freshness check compares graph revision to `git rev-parse HEAD` and falls back when stale
  4. Any unsupported capability is recorded with evidence, not silently skipped
**Plans**: 3 plans

Plans:
- [ ] 03-01: Compile xPay graph with acb; verify symbol/impact/health queries
- [ ] 03-02: Wire retrieval priority + git-revision freshness validation + fallback path
- [ ] 03-03: Integration tests: symbol lookup, impact query, stale-index fallback

### Phase 4: Token Optimization
**Goal:** RTK and Headroom are integrated only where proven compatible; per-task token consumption is measurable
**Mode:** mvp
**Depends on**: Phase 1 (measurement records land in `.memory/`)
**Requirements**: [TOK-01, TOK-02, TOK-03, TOK-04, TOK-05, TOK-06]
**Success Criteria** (what must be TRUE):
  1. RTK bridge test in ZCode shows rewritten commands with exit codes + error messages preserved, OR an "unsupported" record with evidence
  2. Headroom compatibility test passes against ZCode runtime + provider, OR an "unsupported" record with evidence
  3. Token harness reports input/output/cached tokens per task (retries included)
  4. Compression audit shows zero protected-content losses (CTX-07 classes)
  5. Secrets scan of all memory + benchmark artifacts passes
**Plans**: 3 plans

Plans:
- [ ] 04-01: RTK↔ZCode hook bridge experiment (claude/opencode processors) — prove or declare unsupported
- [ ] 04-02: Headroom compatibility test — prove or declare unsupported
- [ ] 04-03: Per-task token measurement harness + prompt-cache check + protected-content audit

### Phase 5: Checkpoint & Resume
**Goal:** Context resets are safe: complete checkpoints before, faithful resume after, no repeated completed work
**Mode:** mvp
**Depends on**: Phase 2
**Requirements**: [CHK-01, CHK-02, CHK-03, CHK-04]
**Success Criteria** (what must be TRUE):
  1. Checklist-based checkpoint captures all 8 required items (STATE, decisions, requirements, files+revision, tests, blockers, next action, verification)
  2. Checkpoint validation fails loudly when any item is missing
  3. Simulated full reset → resume restores rules, state, requirements/decisions, and validates git revision
  4. Resume test proves completed work is not restarted
**Plans**: 3 plans

Plans:
- [ ] 05-01: Checkpoint procedure — STATE.md + `.memory/` updates + completeness checklist
- [ ] 05-02: Resume procedure — mandatory reload, state restore, revision validation
- [ ] 05-03: End-to-end test: full context reset → verified resume

### Phase 6: QA & Acceptance
**Goal:** Every acceptance gate from the brief is demonstrably met with benchmark evidence
**Mode:** mvp
**Depends on**: Phase 3, Phase 4, Phase 5
**Requirements**: [QA-01, QA-02, QA-03, QA-04, QA-05, QA-06, QA-07]
**Success Criteria** (what must be TRUE):
  1. Restart, compaction, and full reset each have recorded pass evidence
  2. Recall tests pass: requirements, owner decisions, invariants; failed tests survive resume
  3. Stale/contradictory memory detection behaves safely under test
  4. Baseline vs optimized benchmark table reports input/output/cached tokens, tokens/task, recall, repeated-work rate, resume success, QA regression — on identical workloads
  5. Acceptance-gates checklist in VERIFICATION.md is all-green with evidence links
**Plans**: 3 plans

Plans:
- [ ] 06-01: Recall/invariant/stale/contradictory/failed-test preservation tests
- [ ] 06-02: Baseline vs optimized token benchmark (identical representative workloads)
- [ ] 06-03: Acceptance-gate review, VERIFICATION.md sign-off, final evidence report

## Coverage Validation

| Phase | Requirements | Count |
|-------|-------------|-------|
| 1 | MEM-01..08 | 8 |
| 2 | CTX-01..10 | 10 |
| 3 | CODE-01..04 | 4 |
| 4 | TOK-01..06 | 6 |
| 5 | CHK-01..04 | 4 |
| 6 | QA-01..07 | 7 |
| **Total** | | **39 / 39 v1 ✓** |
