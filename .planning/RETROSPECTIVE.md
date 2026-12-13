# Retrospective — milestone v1.1 Platform Demo & UAT (closed 2026-12-13)

## What went well

- **Evidence-first culture held:** every phase verification carries real
  command + exit + output; two contradicted evidence rows (dispute `accepted`,
  audit "26 rows + payout") were found by an independent audit and corrected
  against live data instead of being rationalised.
- **The 11-UI-SPEC contract made Phase 11 a single sitting:** mechanism
  (`XPAY_DOCS_BASE_URL`), copy, placement table and check assertions were all
  pre-decided — implementation + tests + verification landed in one commit
  without reopenning design questions.
- **Staging stayed usable throughout:** healthz/readyz green across the cycle;
  MCP full OAuth flow completed against the live instance with a scripted,
  re-runnable driver (`/tmp/xpay-mcp-oauth/run_flow.py`).
- **Honest scope control:** gaps (SSRF, retry schedule, OIDC, agent-run UAT-06)
  were recorded as gaps with reasons — no gate was passed by editing code or
  fabricating output.

## What was hard

- **Host contention:** load average 200+ (long-running Android emulator +
  background workers) turned `coverage:frontend` into an environmental flake
  (worker start timeouts) even though the plain test suite passed 439/439.
- **Environment archaeology:** the staging process reads its master key from
  `PAYMUX_MASTER_KEY_FILE` (not `deploy/staging.env`), cookies are `Secure`
  over plain http, and TOTP anti-replay rejects reused codes — three
  undocumented details the OAuth script had to discover empirically.
- **Stale planning state:** `STATE.md` still said "Phase 8, not started" three
  phases after the fact; the audit had ticked 13/19 requirements in an
  uncommitted working tree. Closure required reconciling three sources
  (STATE, audit, summary) before anything could be ticked.

## What we would do differently

1. Run `coverage:frontend` in CI at low load, or drop the 100% global
   threshold in favour of per-critical-path thresholds — an environmental
   flake should not be indistinguishable from a real regression.
2. Record environment quirks (master-key file, Secure-cookie-over-http, TOTP
   replay window) in `docs/UAT-ENV.md` the first time they are hit, not the
   third.
3. Keep STATE.md in lockstep with phase-close commits (the phase-close commit
   pattern exists — `docs(07/08/09): close phase N` — but the repo-index
   STATE was never updated alongside).
4. Human-only REQs (UAT-06) should be flagged at planning time as
  "owner must schedule", not discovered as the last open row at closure.

## Numbers

- 19/19 requirements closed; 5 phases; 5 plans; 28 commits in the milestone
  range (`2edf9a50..HEAD` at close, before the closure commits themselves).
- 11 Thai guides; 10-section UAT checklist; 4 console help links; 20 MCP tools
  exercised through a full OAuth grant.
