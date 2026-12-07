> Owner-supplied full brief (verbatim paste), 2026-12-06. This is the primary
> source of truth for scope, superseding the condensed
> `IDEA-token-efficient-memory.md` where the two differ (owner decision
> 2026-12-06). The condensed IDEA remains as historical context.

# ZCODE + GSD — PROJECT-WIDE PERSISTENT MEMORY AND TOKEN OPTIMIZATION

## 01. ROLE

Act as a Principal Software Architect, Context Engineer, AI Coding Agent Engineer, and QA Engineer.

Upgrade the existing ZCode + GSD development environment into a token-efficient, persistent-memory, self-resuming development system.

Implement this system across the entire current project.

This is an implementation task, not a documentation-only task.

## 02. PRIMARY OBJECTIVES

- Minimize total LLM token consumption.
- Preserve project knowledge across sessions.
- Preserve all requirements and owner decisions.
- Preserve architecture and business rules.
- Prevent repeated work.
- Prevent context degradation.
- Prevent agents from forgetting completed tasks.
- Enable automatic or explicit task recovery after context reset.
- Maintain consistent behavior across all agents and subagents.
- Preserve complete QA evidence.
- Complete tasks from planning through verified execution.

## 03. NON-NEGOTIABLE CONSTRAINTS

- ZCode is the primary coding runtime.
- GSD is the primary workflow and project-state manager.
- DO NOT use GoClaw.
- DO NOT introduce another agent orchestrator.
- DO NOT duplicate existing GSD functionality.
- DO NOT rewrite the existing project architecture.
- DO NOT remove existing rules or requirements.
- DO NOT modify production systems.
- DO NOT introduce unnecessary infrastructure.
- DO NOT blindly compress critical information.
- DO NOT assume unsupported ZCode or GSD APIs.
- DO NOT fabricate tool capabilities or test results.
- DO NOT stop after creating documentation.
- Correctness always takes priority over token reduction.

Use existing capabilities before introducing new dependencies.

## 04. PHASE 00 — ENVIRONMENT DISCOVERY

Inspect the actual project and installed development environment.

Discover:

- ZCode version and runtime configuration.
- GSD version and installation method.
- GSD workflow commands.
- ZCode rules and instruction discovery mechanism.
- Supported project-level rules.
- Supported global rules.
- Supported skills.
- Supported hooks.
- Supported subagents.
- Supported MCP servers.
- Existing context compaction behavior.
- Existing token usage metrics.
- Existing RTK installation.
- Existing Headroom configuration.
- Existing AgenticCodebase installation.
- Existing code indexes.
- Existing project memory.
- Existing AGENTS.md files.
- Existing .planning/ directory.
- Existing QA workflows.

Inspect actual configuration files and source implementations.

Never assume that features from Claude Code, Codex, Cursor, or other coding runtimes are automatically supported by ZCode.

Create a capability matrix with:

- Capability
- Current implementation
- Supported
- Unsupported
- Integration method
- Required changes
- Verification evidence

Preserve existing configurations and create backups before modifications.

## 05. PHASE 01 — PROJECT-WIDE RULE ENGINE

Create or update the actual ZCode-supported project instruction files.

Use AGENTS.md where supported.

Integrate with the existing ZCode rule mechanism discovered in Phase 00.

The root project rules must apply to:

- Primary agent
- Planner agent
- Research agent
- Architect agent
- Backend agent
- Frontend agent
- Database agent
- QA agent
- Security agent
- Review agent
- Debugging agent
- Every supported subagent
- Every GSD phase
- Every GSD task
- Every future development session

Subdirectories must inherit root rules.

Module-specific rules may extend root rules but must not override mandatory project constraints.

Define instruction precedence:

1. Runtime and security policies.
2. Explicit authorized owner instructions.
3. Mandatory project invariants.
4. Accepted architecture decisions.
5. Active GSD requirements and phase constraints.
6. Module-specific rules.
7. Agent-specific skills.
8. Retrieved historical lessons.

If instructions conflict, do not silently choose.

Record the conflict and resolve it using the authorized project decision process.

Mandatory rules must remain concise and reference detailed documents instead of duplicating their entire contents.

Verify rule inheritance using actual agent execution.

## 06. PHASE 02 — CANONICAL PROJECT MEMORY

Use existing GSD planning artifacts as the canonical project-state layer.

Discover and preserve the actual installed GSD directory structure.

Expected artifacts may include:

- .planning/PROJECT.md
- .planning/REQUIREMENTS.md
- .planning/ROADMAP.md
- .planning/STATE.md
- .planning/config.json
- .planning/codebase/
- .planning/research/
- .planning/phases/

Preserve existing phase artifacts:

- CONTEXT.md
- PLAN.md
- SUMMARY.md
- VERIFICATION.md
- UAT.md

Do not create competing project-state systems.

Add supplemental memory only where existing GSD artifacts are insufficient.

Proposed structure:

```text
.memory/
├── INDEX.json
├── INVARIANTS.md
├── DECISIONS.jsonl
├── FACTS.jsonl
├── LESSONS.jsonl
├── ERROR_INDEX.jsonl
├── VERIFIED_CASES.jsonl
├── context-policy.yaml
├── artifacts/
├── benchmarks/
└── checkpoints/
```

Use existing equivalent files instead of creating duplicates.

Every persistent memory record must contain:

- Unique memory ID
- Project ID
- Memory type
- Content
- Source reference
- Git revision
- Verification status
- Created timestamp
- Updated timestamp
- Applicable scope
- Supersedes reference where applicable

Memory statuses:

- CANDIDATE
- VERIFIED
- STALE
- SUPERSEDED
- INVALIDATED

Only verified, applicable memory may be treated as an established fact.

Do not silently overwrite historical decisions.

Preserve revision history.

## 07. PHASE 03 — MEMORY CLASSIFICATION

Implement six logical memory categories.

### CORE MEMORY

Contains:

- Mandatory project rules
- Security policies
- Business invariants
- Owner constraints
- Architecture constraints

Core memory must not be removed by context compression.

### WORKING MEMORY

Contains:

- Current phase
- Current task
- Current objective
- Completed steps
- Pending steps
- Blockers
- Current Git revision
- Next action

Use GSD STATE.md as the authoritative task-state source.

### DECISION MEMORY

Contains:

- Owner decisions
- Architecture decisions
- Accepted technical trade-offs
- Rejected alternatives
- Decision scope
- Decision history

### EPISODIC MEMORY

Contains:

- Previous implementation cases
- Bugs
- Root causes
- Fixes
- Failed approaches
- Verified outcomes

### PROCEDURAL MEMORY

Contains:

- Skills
- Development workflows
- QA procedures
- Deployment procedures
- Repeatable engineering processes

### CODE MEMORY

Contains:

- Symbols
- Functions
- Classes
- Interfaces
- API contracts
- Database schemas
- Dependencies
- Call graphs
- Test mappings

Source code and Git remain the authoritative implementation sources.

Code indexes are retrieval accelerators, not independent sources of truth.

## 08. PHASE 04 — CONTEXT ENGINE

Implement a reusable context-management mechanism compatible with ZCode and GSD.

Use native skills, scripts, hooks, or workflow steps discovered during environment inspection.

Do not assume a particular integration API exists.

Context assembly pipeline:

```text
TASK
  ↓
LOAD MANDATORY RULES
  ↓
LOAD GSD STATE
  ↓
CLASSIFY TASK
  ↓
RETRIEVE REQUIREMENTS
  ↓
RETRIEVE DECISIONS
  ↓
RETRIEVE CODE SYMBOLS
  ↓
RETRIEVE VERIFIED CASES
  ↓
VALIDATE SOURCE REVISIONS
  ↓
DEDUPLICATE
  ↓
SELECTIVE COMPRESSION
  ↓
TOKEN BUDGET VALIDATION
  ↓
EXECUTION
```

Always load:

- Current task objective.
- Applicable mandatory rules.
- Current GSD checkpoint.
- Relevant security constraints.
- Relevant business invariants.
- Acceptance criteria.

Retrieve on demand:

- Historical decisions.
- Previous phase summaries.
- Related implementation cases.
- Source code.
- Database definitions.
- API contracts.
- Previous test evidence.
- Detailed logs.

Never load the entire repository, entire planning history, or every historical memory record without a demonstrated requirement.

Use progressive disclosure:

1. Retrieve identifiers and metadata.
2. Retrieve matching summaries.
3. Retrieve exact source sections.
4. Retrieve complete artifacts when necessary.

## 09. PHASE 05 — ADAPTIVE TOKEN BUDGET

Implement configurable token-budget targets.

Initial policy:

```yaml
version: 1

runtime:
  agent: zcode
  workflow: gsd

context:
  strategy: adaptive

  budgets:
    small_task: 4000
    bug_fix: 8000
    feature: 16000
    architecture: 32000
    refactoring: 48000
    full_audit: 64000

  reserve_output_tokens: true

  protected:
    - mandatory_rules
    - owner_decisions
    - security_constraints
    - business_invariants
    - active_requirements
    - acceptance_criteria
    - failing_assertions
    - active_task_state

  compression:
    enabled: true
    deduplicate: true
    preserve_source_references: true
    preserve_raw_artifacts: true
    fixed_compression_ratio: false

  checkpoint:
    before_compaction: true
    after_task: true
    after_verification: true
    before_session_end: true

retrieval:
  strategy: hybrid
  initial_top_k: 5
  adaptive_top_k: true
  verified_first: true
  validate_revision: true

qa:
  require_evidence: true
  pass_only: true
```

These are implementation policy values, not assumed native ZCode configuration properties.

Implement an adapter or supported integration.

Token budgets are soft targets.

Expand context when required for correctness.

Use actual model tokenizers or provider usage metrics where available.

Reserve sufficient capacity for tool calls, reasoning, output, and verification.

Never truncate mandatory context merely to satisfy a numerical target.

## 10. PHASE 06 — CODE INTELLIGENCE

Integrate AgenticCodebase where installed and compatible.

Use retrieval priority:

```text
Exact Symbol
  → Definition
  → References
  → Dependencies
  → Call Graph
  → Change Impact
  → Exact Text Search
  → Semantic Search
  → Full Source Inspection
```

Requirements:

- Search relevant symbols before reading entire files.
- Identify callers and dependencies.
- Identify affected tests.
- Identify impacted API contracts.
- Identify database dependencies.
- Validate indexes against current Git revision.
- Refresh indexes after relevant changes.
- Fall back to direct source inspection when indexes are unavailable.

Never treat stale indexes as current implementation truth.

Use existing tools such as ripgrep, Git, language servers, and AST tools as fallback mechanisms.

Do not make optional code-intelligence tools mandatory blockers when equivalent verified retrieval is available.

## 11. PHASE 07 — RTK INTEGRATION

Integrate RTK with supported terminal commands when available.

Optimize repetitive output from:

- Git
- Build systems
- Compilers
- Test runners
- Package managers
- Docker
- Kubernetes
- File listing
- Search commands
- Linters

Preserve:

- Exit codes
- Error messages
- Failing assertions
- Stack traces required for debugging
- Security warnings
- SQL errors
- Migration errors
- Test failure details

Store permitted full outputs externally when necessary.

Return concise summaries and artifact references.

Never hide failures to reduce token consumption.

Provide a raw-output fallback.

Verify that optimized commands preserve execution semantics.

## 12. PHASE 08 — HEADROOM INTEGRATION

Headroom is optional.

Inspect actual compatibility with:

- ZCode runtime
- Configured LLM provider
- Model API protocol
- Streaming responses
- Tool calls
- MCP calls
- Structured outputs

Do not enable global compression before compatibility tests pass.

Do not force a fixed 90% compression ratio.

Apply selective compression only to eligible context.

Never compress protected instructions or remove required evidence.

Preserve original permitted context externally when necessary.

Provide fail-safe bypass when:

- Structured messages become invalid.
- Tool calls fail.
- Model responses become incompatible.
- Critical memory is missing.
- QA accuracy regresses.

Use prompt caching where supported by the model provider.

Track cached tokens separately from actual token reductions.

## 13. PHASE 09 — AUTOMATIC MEMORY WRITE-BACK

After each verified milestone, persist:

- Task ID
- Requirement IDs
- Objective
- Current status
- Decisions
- Modified files
- Git revision
- Root cause
- Implementation summary
- Tests executed
- Tests passed
- Tests failed
- Evidence references
- Remaining work
- Blockers
- Exact next action

Do not store unnecessary conversational text.

Do not store private model reasoning.

Do not store API keys, credentials, access tokens, or secrets.

Store facts, decisions, observable actions, and evidence.

Automatically propose useful historical cases after successful verification.

Memory promotion flow:

```text
OBSERVATION
  → CANDIDATE
  → SOURCE VALIDATION
  → QA VERIFICATION
  → VERIFIED MEMORY
```

Failed approaches may be retained as verified negative outcomes when supported by evidence.

## 14. PHASE 10 — CONTEXT COMPACTION AND SESSION RESUME

Before context compaction or session reset:

1. Save current GSD state.
2. Save newly confirmed decisions.
3. Save completed requirements.
4. Save pending requirements.
5. Save modified files and Git revision.
6. Save test outcomes.
7. Save unresolved blockers.
8. Save exact next action.
9. Save references to original evidence.
10. Validate checkpoint completeness.

After context reset:

1. Reload mandatory project rules.
2. Read GSD STATE.md.
3. Restore current phase and task.
4. Retrieve applicable requirements.
5. Retrieve applicable decisions.
6. Verify current Git revision.
7. Validate working-tree changes.
8. Retrieve relevant evidence.
9. Resume from the last verified checkpoint.

Never restart completed work without evidence that it is invalid.

If automatic lifecycle hooks are unsupported, implement explicit checkpoint and resume steps inside the supported GSD workflow.

Do not claim automation exists until verified.

## 15. PHASE 11 — MULTI-AGENT MEMORY SHARING

All supported ZCode agents and subagents must use the same canonical project memory.

Agents must not maintain conflicting independent project states.

Each delegated task must receive a minimal task package:

```json
{
  "task_id": "",
  "objective": "",
  "requirement_ids": [],
  "decision_refs": [],
  "invariant_refs": [],
  "allowed_scope": [],
  "source_revision": "",
  "acceptance_criteria": [],
  "evidence_required": [],
  "token_budget": 16000
}
```

Subagents must return structured results:

```json
{
  "task_id": "",
  "status": "PASS_OR_FAIL",
  "summary": "",
  "modified_files": [],
  "tests_executed": [],
  "evidence_refs": [],
  "new_memory_refs": [],
  "blockers": [],
  "next_action": ""
}
```

Do not forward full conversation history to every subagent.

Do not forward unrelated source files.

Prevent concurrent memory-write conflicts.

Use file locking, atomic writes, or another verified concurrency mechanism.

The primary agent must validate subagent results before updating canonical GSD state.

## 16. PHASE 12 — GSD WORKFLOW ENFORCEMENT

Integrate memory and context rules into all supported GSD lifecycle operations.

Required logical lifecycle:

```text
NEW TASK
  → RESTORE STATE
  → RETRIEVE CONTEXT
  → RESEARCH
  → PLAN
  → VALIDATE PLAN
  → EXECUTE
  → TEST
  → VERIFY
  → SAVE MEMORY
  → UPDATE STATE
  → NEXT TASK
```

Every phase must inherit project rules.

Every task must have acceptance criteria.

Every completed task must have verification evidence.

Every session must be resumable.

Every agent must obey the same memory protocol.

Integrate with discovered GSD commands rather than inventing unsupported command names.

Avoid modifying installed upstream GSD packages directly when supported project-local extensions are available.

Preserve upgrade compatibility.

## 17. PHASE 13 — MANDATORY QA PIPELINE

For each implementation task, execute applicable verification gates in the correct dependency order:

```text
CODE INDEX
  → STATIC ANALYSIS
  → UNIT TEST
  → DOMAIN TEST
  → DATABASE TEST
  → API CONTRACT
  → FRONTEND TEST
  → SECURITY
  → IDEMPOTENCY
  → CONCURRENCY
  → BUSINESS FLOW
  → RECONCILIATION
  → E2E
  → REGRESSION
  → FINAL VERIFICATION
```

Apply existing project-specific mandatory QA requirements.

Do not replace existing test suites.

Mark non-applicable gates explicitly with justification.

Failure handling:

```text
FAIL
  → STOP
  → ROOT CAUSE
  → FIX
  → RERUN
  → VERIFY
```

Never report PASS when tests were not executed.

Never mock critical business flows solely to obtain passing tests.

## 18. PHASE 14 — MEMORY AND CONTEXT TESTING

Create automated tests covering:

- MEMORY-001: Complete context reset.
- MEMORY-002: Session restart and resume.
- MEMORY-003: Agent switching where supported.
- MEMORY-004: Model switching where supported.
- MEMORY-005: Requirement recall.
- MEMORY-006: Owner decision recall.
- MEMORY-007: Business invariant preservation.
- MEMORY-008: Stale memory detection.
- MEMORY-009: Contradictory memory detection.
- MEMORY-010: Duplicate memory prevention.
- MEMORY-011: Failed test preservation.
- MEMORY-012: Source revision mismatch.
- MEMORY-013: Missing checkpoint recovery.
- MEMORY-014: Concurrent memory writes.
- MEMORY-015: Secret leakage prevention.
- MEMORY-016: Context compression integrity.
- MEMORY-017: Project rule inheritance.
- MEMORY-018: Subagent rule inheritance.
- MEMORY-019: Existing GSD workflow regression.
- MEMORY-020: Cross-project memory isolation.
- MEMORY-021: Large artifact retrieval.
- MEMORY-022: Protected context exceeds budget.
- MEMORY-023: Code index unavailable.
- MEMORY-024: Headroom compatibility and fallback.
- MEMORY-025: RTK raw-output fallback.

Test recovery using a genuinely fresh context.

Do not simulate successful memory retrieval by passing the original conversation history.

## 19. PHASE 15 — TOKEN BENCHMARK

Measure baseline and optimized workloads.

Use representative tasks with identical requirements and acceptance criteria:

- Small bug fix.
- Backend feature.
- Frontend feature.
- Database migration.
- API integration.
- Security review.
- Full business-flow QA.
- Multi-session implementation.
- Repository architecture review.

Measure:

- Total input tokens.
- Total output tokens.
- Cached tokens.
- Reasoning tokens where reported.
- Tool-call tokens.
- Subagent tokens.
- Retrieval tokens.
- Summarization tokens.
- Retry tokens.
- Total tokens per completed task.
- Execution duration.
- Memory retrieval recall.
- Requirement preservation.
- Task resume success.
- Repeated work rate.
- QA regression rate.

Initial optimization targets:

- At least 50% reduction in total tokens on representative context-heavy workloads.
- Target 70–90% reduction where redundant context dominates.
- 100% preservation of mandatory requirements in the test suite.
- 100% preservation of protected owner decisions in the test suite.
- 100% successful resume in the defined recovery test cases.
- Zero observed critical QA regressions.
- Zero observed secret leakage.

These are acceptance targets, not assumed benchmark results.

If optimization reduces correctness, reject the optimization.

## 20. REQUIRED PROJECT DELIVERABLES

Create or update the following using actual supported project locations:

```text
AGENTS.md

.planning/
  Existing canonical GSD artifacts

.memory/
  INDEX.json
  INVARIANTS.md
  DECISIONS.jsonl
  FACTS.jsonl
  LESSONS.jsonl
  ERROR_INDEX.jsonl
  VERIFIED_CASES.jsonl
  context-policy.yaml
  artifacts/
  benchmarks/

docs/
  ai/
    CONTEXT-ARCHITECTURE.md
    MEMORY-PROTOCOL.md
    RULE-INHERITANCE.md
    GSD-INTEGRATION.md
    TOKEN-BENCHMARK.md
    COMPATIBILITY-MATRIX.md
    TROUBLESHOOTING.md
```

Additionally create:

- Actual ZCode-supported rules.
- Actual ZCode-compatible skills.
- Context retrieval utilities.
- Checkpoint utilities.
- Memory validation utilities.
- Automated tests.
- Token benchmark scripts.
- Integration configuration.
- Recovery procedures.
- Setup and verification commands.

Use existing equivalents rather than creating duplicate files.

Follow existing repository languages and engineering conventions.

Prefer lightweight file-based storage initially.

Do not introduce PostgreSQL, pgvector, or another memory service unless measured requirements justify it.

## 21. REQUIRED FINAL REPORT

Provide:

1. Existing environment findings.
2. Supported ZCode capabilities.
3. Supported GSD capabilities.
4. Implemented project rules.
5. Actual rule file locations.
6. Rule inheritance evidence.
7. Implemented skills.
8. Memory architecture.
9. Context optimization mechanisms.
10. Checkpoint and resume mechanisms.
11. Modified files.
12. Executed test commands.
13. Test results.
14. Baseline token usage.
15. Optimized token usage.
16. Measured reduction percentage.
17. Unsupported capabilities.
18. Remaining blockers.
19. Recovery instructions.
20. Exact commands for normal daily operation.

Do not report estimated savings as measured results.

## 22. DEFINITION OF DONE

The implementation is complete only when:

- Project-wide rules are installed and verified.
- ZCode loads applicable rules during actual execution.
- GSD remains the canonical workflow manager.
- Every supported agent inherits mandatory rules.
- Persistent project memory is operational.
- Context retrieval is operational.
- Token optimization is operational.
- Checkpoint creation is operational.
- Fresh-context resume is verified.
- Existing project functionality remains intact.
- QA gates pass.
- Token reduction is measured.
- Documentation reflects actual implementation.
- No critical blocker remains unresolved.

## 23. EXECUTION DIRECTIVE

START NOW.

Use GSD to create the implementation phases.

Execute the entire workflow:

```text
DISCOVER
  → AUDIT
  → PLAN
  → IMPLEMENT
  → INTEGRATE
  → UNIT TEST
  → INTEGRATION TEST
  → MEMORY TEST
  → TOKEN BENCHMARK
  → VERIFY
  → DOCUMENT
```

Do not stop after planning.

Do not stop after creating AGENTS.md.

Do not stop after generating skills.

Do not stop after installing tools.

Continue through verified implementation.

For non-critical implementation choices, choose the smallest reversible solution consistent with existing project conventions.

For conflicting requirements or destructive changes, stop only the affected operation, record the blocker, and continue independent safe work.

Apply this protocol to the entire current project and all subsequent GSD development tasks.

ZCODE + GSD ONLY.

NO GOCLAW.

PERSISTENT MEMORY.

MINIMAL CONTEXT.

VERIFIED EXECUTION.