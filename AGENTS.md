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
