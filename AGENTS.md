# Repository agent instructions

- Use the repository's configured GitHub identity for commits (`user.name` and
  `user.email`).
- Never add AI attribution or `Co-authored-by` trailers.

## GSD workflow

- Read `CLAUDE.md` (GSD guidance) at session start; `.planning/` is the canonical
  project state (`STATE.md` = current position, `PROJECT.md`/`REQUIREMENTS.md`/
  `ROADMAP.md` = scope).
- Start planned work through GSD entry points (`/gsd:quick`, `/gsd:execute-phase`,
  …); supplemental memory lives in `.memory/` (never replaces `.planning/`).

## Agent memory workflow

Use the six phases below as the agent memory implementation sequence. Check
[the GSD roadmap](.planning/ROADMAP.md) and [project state](.planning/STATE.md)
for implementation status and map work by deliverable because GSD phase
numbers differ. See [the project rule](.cursor/rules/agent-memory.mdc) for
operating and acceptance criteria.

1. **Persistent Task State** — Maintain Checkpoints, Owner Decisions, and Core Rules.
2. **Token Optimization** — Use RTK and Headroom where verified and preserve Protected Context.
3. **Shared Memory MCP** — Build the Memory Server with Go, PostgreSQL, and pgvector.
4. **Code Intelligence** — Integrate AgenticCodebase, Hybrid Search, and Change Impact analysis.
5. **Local Memory Agent** — Use Qwen3 on AI Box for Extraction, Classification, and Summarization.
6. **Memory QA** — Verify retrieval, checkpoint/resume, protected context, and token savings against test evidence.

Resume from GSD state and the relevant checkpoint. Keep owner decisions and
project invariants available throughout the task. Use
[the context policy](.memory/context-policy.yaml) when selecting or compressing context.
