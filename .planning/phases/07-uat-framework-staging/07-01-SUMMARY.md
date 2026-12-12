# 07-01 SUMMARY — staging UAT URL + health evidence + local demo (docs/UAT-ENV.md)

**Status:** COMPLETED (2026-12-12) · requirements ENV-01, ENV-03 · plan `.planning/phases/07-uat-framework-staging/07-01-PLAN.md`

## What was done

- Created `docs/UAT-ENV.md` (new, single source for UAT URL):
  - **ENV-01**: standard UAT URL table (`http://127.0.0.1:18081`, internal `19100`, compose file + env file names) copied from `docs/OPERATIONS-RUNBOOK.md` section 1, with link to that runbook heading; plus REAL health-check evidence (command + output + `exit=`) captured 2026-12-12.
  - **ENV-03**: local demo reproduction, 9 steps copy-paste ready (go build → env bootstrap → first-run setup → simulator → webhook receiver → pay `49900` with `Idempotency-Key` → awkward cases → payment-tester via worktree `/Volumes/M2_1TB/xdev/xPay-payment-tester` + `feat/payment-test-app`, port note `:9090` / 18080-19100 fallback → reset), each pointing at real `quickstart.md#…` anchors.

## Evidence (commands run, exit codes)

| # | Command | Exit | Output / note |
|---|---------|------|---------------|
| 1 | `docker compose --env-file deploy/staging.env -f deploy/docker-compose.staging.yml up -d --build` | **1** | build step `#26` failed: `docs/embed.go:15:12: pattern i18n: no matching files found` — recorded **honestly in the doc as a rebuild blocker**; stack keeps running on the existing image |
| 2 | `curl -fsS http://127.0.0.1:18081/healthz; echo "exit=$?"` | **0** | `{"status":"ok"}` / `exit=0` |
| 3 | `curl -fsS http://127.0.0.1:18081/readyz; echo "exit=$?"` | **0** | `{"status":"ready"}` / `exit=0` |
| 4 | `go test ./docs/ -count=1` | **0** | `ok github.com/xpopit/xpay/docs 0.745s` (link/anchor test for the new doc) |
| 5 | acceptance greps (see below) | 0 | all thresholds met |
| 6 | `git status --porcelain pkg/hub/looseperms_test.go paymux-thai` | — | still ` M` as before — owner-dirty files untouched |

### Acceptance greps (07-01 task 1)

```
A1 grep -Fc 'XPAY_MASTER_KEY=$(head -c32 /dev/urandom | base64)' → 1  (≥1 ✓)
A2 grep -Fc 'xPay-payment-tester'                                → 1  (≥1 ✓)
A3 grep -Fc 'feat/payment-test-app'                              → 1  (≥1 ✓)
A4 grep -Fc 'Idempotency-Key'                                    → 2  (≥1 ✓)
A5 grep -Fc '49900'                                              → 2  (≥1 ✓)
A6 grep -Fc 'go run .'                                           → 1  (≥1 ✓)
A7 grep -Fc ':9090'                                              → 1  (≥1 ✓)
A8 grep -Fc 'quickstart.md#'                                     → 6  (≥6 ✓)
A9 grep -Ec 'pmx_(test|live)_(sk|pk)_[A-Za-z0-9]+'                → 0  (==0 ✓)
```

### Verification section (07-01 plan)

1. `go test ./docs/ -count=1` → exit 0 ✓
2. `grep -Ec 'XPAY_MASTER_KEY=[A-Za-z0-9+/]{40}|pmx_(test|live)_(sk|pk)_[A-Za-z0-9]+|whsec_[A-Za-z0-9]+' docs/UAT-ENV.md` → 0 ✓
3. `grep -Fc 'exit=' docs/UAT-ENV.md` → 6 (≥2 ✓)
4. `git status --porcelain pkg/hub/looseperms_test.go paymux-thai` → both still ` M` (untouched ✓)

Threat model checks: T-7-01 no secrets in doc (grep=0) ✓ · T-7-02 no outbound `https?://` links (`grep -Ec '\]\(https?://'` → 0) ✓ · T-7-03 health evidence is real output with `exit=` lines (not fabricated) ✓

## Honest findings / blockers recorded (not hidden)

- **Rebuild blocker:** `docker compose … up -d --build` exits 1 — `docs/embed.go:15:12: pattern i18n: no matching files found` inside the build container, though `docs/i18n/*.json` exists in the working tree (tracked by git, no `.dockerignore` at repo root). Suspected Dockerfile/`COPY . .` context or Dockerfile-level ignore; needs root-cause before the next staging image rebuild. The RUNNING stack is unaffected (healthz/readyz both exit 0 on the existing image).
- `127.0.0.1:8080` occupancy (xerp-serv) and the 18080/19100 fallback are documented per UAT-GUIDE F12 deviation.
- No staging process was added beyond the pre-existing stack (pid 36558 already listening on 18081 before this task; not killed — it is the shared staging environment).

## Files

- Created: `docs/UAT-ENV.md`
- Created: `.planning/phases/07-uat-framework-staging/07-01-SUMMARY.md` (this file)
- Not touched: `pkg/hub/looseperms_test.go`, `paymux-thai` (owner-dirty), all other repo files

## Commit

none — plan output requires SUMMARY only; no commit requested by this card (lead decides when to fold `docs/UAT-ENV.md` + SUMMARY into a commit). Not pushed/merged.
