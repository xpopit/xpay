# IDEA — ZCode + GSD Token-Efficient Persistent Memory

> Source: owner-supplied project brief (verbatim), 2026-12-06. This is the idea
> document for `/gsd:new-project --auto`.

## OBJECTIVE

Extend the existing ZCode + GSD development workflow to minimize total token consumption without losing project knowledge, requirements, owner decisions, business invariants, task progress, or QA evidence.

## HARD CONSTRAINTS

- Use ZCode as the primary coding runtime.
- Use GSD as the primary workflow and project-state manager.
- DO NOT use GoClaw.
- DO NOT introduce another agent orchestrator.
- DO NOT duplicate existing GSD functionality.
- Preserve existing GSD workflows and planning artifacts.
- Preserve existing project requirements and decisions.
- Never delete original evidence to reduce context size.
- Never sacrifice correctness for token savings.
- Never claim successful execution without evidence.

## PHASE 01 — AUDIT EXISTING ENVIRONMENT

Inspect the actual installed versions and configurations of:

- ZCode
- GSD
- RTK
- Headroom
- AgenticCodebase
- Existing MCP servers
- Existing skills
- Project AGENTS.md
- Existing .planning/ directory

Verify actual runtime capabilities.

Do not assume unsupported hooks, commands, configuration properties, subagent APIs, or MCP capabilities.

Identify duplicate functionality and existing context-management mechanisms.

Record findings before implementation.

## PHASE 02 — GSD PERSISTENT MEMORY

Use existing GSD artifacts as the canonical project state:

- PROJECT.md
- REQUIREMENTS.md
- ROADMAP.md
- STATE.md
- CONTEXT.md
- PLAN.md
- SUMMARY.md
- VERIFICATION.md

Do not replace or duplicate these files.

Create supplemental memory only where GSD lacks the required functionality.

Add:

- .memory/DECISIONS.jsonl
- .memory/INVARIANTS.md
- .memory/LESSONS.jsonl
- .memory/ERROR_INDEX.jsonl
- .memory/context-policy.yaml

Every memory record must include a source reference, verification status, timestamp, and applicable project revision.

## PHASE 03 — CONTEXT OPTIMIZATION SKILL

Create a reusable ZCode-compatible context-management skill.

Implement:

1. Task classification.
2. Adaptive token budgeting.
3. Mandatory context loading.
4. Requirement-level retrieval.
5. Decision-level retrieval.
6. Symbol-level code retrieval.
7. Context deduplication.
8. Selective tool-output compression.
9. External artifact references.
10. Checkpoint validation.

Do not load the entire codebase or planning history unless required.

Never compress protected business rules or security constraints.

Use the installed runtime's supported skill and hook mechanisms. If hooks are unsupported, integrate through explicit GSD workflow steps.

## PHASE 04 — CODE INTELLIGENCE

Integrate AgenticCodebase if available.

Use this retrieval priority:

1. Exact symbol lookup.
2. Definition and reference lookup.
3. Dependency graph.
4. Change impact analysis.
5. Exact text search.
6. Semantic retrieval.
7. Full-file inspection when required.

Validate code indexes against the current Git revision.

Fall back to direct source inspection when indexes are missing or stale.

## PHASE 05 — TOKEN OPTIMIZATION

Integrate RTK for supported CLI commands.

Integrate Headroom only when compatible with the ZCode runtime and model provider.

Do not force a fixed compression percentage.

Preserve:

- Exit codes
- Error messages
- Failing assertions
- Security warnings
- Migration errors
- SQL errors
- Test failures
- Owner decisions
- Acceptance criteria

Store original permitted tool outputs externally when necessary.

Never persist credentials, API keys, access tokens, or other secrets in memory.

Use prompt caching when supported.

Measure total token consumption across all agents, including repeated retrieval and retries.

## PHASE 06 — MEMORY CHECKPOINT AND RESUME

Before context reset:

- Update GSD STATE.md.
- Save newly confirmed decisions.
- Save completed and pending requirements.
- Record modified files and Git revision.
- Record passing and failing tests.
- Record blockers.
- Record exact next action.
- Verify checkpoint completeness.

After context reset:

- Reload mandatory rules.
- Restore GSD state.
- Retrieve relevant requirements and decisions.
- Validate current Git revision.
- Restore relevant source references.
- Resume from the last verified checkpoint.

Do not restart completed work unnecessarily.

## PHASE 07 — QA

Test:

- Session restart.
- Context compaction.
- Context reset.
- Agent switching where supported.
- Requirement retrieval.
- Owner decision recall.
- Business invariant preservation.
- Stale memory detection.
- Contradictory memory detection.
- Failed test preservation.
- Task resume.
- Token consumption regression.
- Secret leakage prevention.

Use identical representative workloads for baseline and optimized benchmarks.

Measure:

- Total input tokens.
- Total output tokens.
- Cached tokens.
- Total tokens per completed task.
- Memory retrieval recall.
- Repeated work rate.
- Task resume success rate.
- QA regression rate.

## ACCEPTANCE GATES

- No lost mandatory requirements.
- No lost owner decisions.
- No skipped mandatory QA gates.
- No stale memory used as verified truth.
- No secret leakage.
- No regression in existing GSD functionality.
- Demonstrated token reduction on representative workloads.
- Successful task resume after complete context reset.

## EXECUTION POLICY

AUDIT → PLAN → IMPLEMENT → UNIT TEST → INTEGRATION TEST → MEMORY TEST → TOKEN BENCHMARK → VERIFY

FAIL → STOP → ROOT CAUSE → FIX → RERUN

Use GSD to execute the implementation in phases.

Do not stop after generating documentation.

Implement and test the actual supported integration.

Report unsupported capabilities and blockers explicitly.

Start with the existing environment. Introduce additional infrastructure only when existing GSD capabilities are insufficient.
