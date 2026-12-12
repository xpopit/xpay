# Phase 7: UAT Framework & Staging - Pattern Map

**Mapped:** 2026-12-12
**Files analyzed:** 5 (new/modified; file split is Claude's discretion per CONTEXT)
**Analogs found:** 5 / 5

Source: `07-CONTEXT.md` (no RESEARCH.md for this phase). This is a documentation-heavy phase — the "code" to copy is doc structure, evidence discipline, and gate-wiring shell conventions.

## File Classification

| New/Modified File | Role | Data Flow | Closest Analog | Match Quality |
|---|---|---|---|---|
| `docs/UAT-CHECKLIST.md` (new inventory, UAT-01; name/split = discretion) | checklist/doc | manual test verification (batch checklist) | `docs/UAT-GUIDE.md` | exact |
| Staging URL/env section (ENV-01; section in checklist doc or line in `docs/OPERATIONS-RUNBOOK.md` — discretion) | config/doc | configuration reference | `docs/OPERATIONS-RUNBOOK.md` §1 + `docs/xpay-guide-th.md` §1 | exact |
| Gate-run evidence record (ENV-02; e.g. `docs/UAT-GATE-RUNS.md` or `.re/` — discretion) | test report/evidence | batch (gate run: command+exit+output) | `.re/round2/closure-matrix.md` + `.re/round2/evidence/gat-03-per-gate-verdicts.md` | exact |
| Local demo reproduction section (ENV-03; doc referencing `docs/quickstart.md`) | doc | request-response walkthrough | `docs/quickstart.md` | exact |
| Optional `scripts/uat-gates.sh` or Makefile target wiring smoke/ci/e2e (ENV-02) | script/config | batch (gate runner) | `scripts/smoke.sh` | role-match |

## Pattern Assignments

### `docs/UAT-CHECKLIST.md` (checklist/doc, manual verification)

**Analog:** `docs/UAT-GUIDE.md` (634 lines, Thai, deposit-withdraw + 13 QA suites) — CONTEXT explicitly says checklist rows follow this style "already familiar to the Thai tester audience (ขั้น / รายการ / ผลที่ควรเห็น) plus an evidence column".

**Checklist table format** (lines 31-37) — copy this row shape and add the required 4th column (`หลักฐาน/สถานะ`):

```markdown
| ขั้น | รายการ | ผลที่ควรเห็น |
|---|---|---|
| 1 | เลือก **ฝาก** แล้วกรอก `100` | รายการฝากสำเร็จ ยอดคงเหลือ **100.00 บาท** |
| 2 | เลือก **ถอน** แล้วกรอก `250` | รายการถอนถูกปฏิเสธด้วยข้อความ **ยอดเงินไม่เพียงพอ** ยอดคงเหลือ **100.00 บาท** |
```

**Evidence-per-row discipline** (§8.2, lines 506-508) — the required three columns CONTEXT mandates (steps / expected / evidence-status) map to this rule:

```markdown
ทุกชุดต้องมี: (1) คำสั่งจริงที่ copy-paste ได้, (2) exit code จริง,
(3) output/สรุปจริง, (4) path ของ log
```

**No-fabricated-results rule** (§8.3, lines 509-513) — carry verbatim into the checklist header:

```markdown
- ห้ามแก้ `results.json`, ห้ามปิดบัง run ที่ล้ม
- ผลที่นับไม่ตรง ต้องรายงานเป็น unconfirmed พร้อมตัวเลขที่พบจริง
```

**Scope/guard header** (lines 67-77) — every checklist doc must open with environment level + prohibitions (test/simulator only, never production — AGENTS.md hard constraint):

```markdown
**ระดับผลของคู่มือชุดนี้: Local demo/sandbox เท่านั้น** — SQLite + connector
Simulator + test mode เท่านั้น **ไม่ใช่** production และ **ไม่แตะระบบชำระเงินจริง**

**ข้อห้าม (มีผลทุกขั้นตอน):**
...
4. ห้ามแก้ไขแต่งตัวเลข หรือปั้นผลเทส — รายงานทุกอย่างตามคำสั่งจริง + exit code จริง
```

**Inventory coverage** (from CONTEXT, UAT-01): setup/first-run, API `/v1`, operator console, pay page, checkout simulator, outbound/inbound webhooks, refunds, apps/keys, providers/routing, settings — plus pointer rows for SDK/examples, connectors, subscriptions, disputes, invoices, payouts, OIDC/MCP (executed phase 9). Every row links to its usage-doc section (DOC-03; placeholders OK until phase 10).

**Thai troubleshooting table style** — secondary analog `docs/xpay-guide-th.md` lines 119-127:

```markdown
| อาการ | วิธีตรวจ |
|---|---|
| เข้าเว็บไม่ได้ | ตรวจ IP และพอร์ตจากตาราง แล้วดู `compose_xpay ps` ... |
```

---

### Staging URL/env section (config/doc, configuration reference)

**Analog:** `docs/OPERATIONS-RUNBOOK.md` §1 (lines 24-30) — dev vs staging comparison table; reuse Round 2 staging host details rather than inventing (CONTEXT discretion: "reuse rather than invent").

```markdown
| | dev (default) | staging (this runbook) |
|---|---|---|
| Environment file | `.env` (gitignored) | `deploy/staging.env` (gitignored) |
| Data | `./data/`, volume `pgdata` | volume `xpay-staging-data`, volume `xpay-staging-pgdata` |
| Public port | `:8080` | `127.0.0.1:18081` |
| Internal port (metrics, pprof, TLS-ask) | `127.0.0.1:9100` | `127.0.0.1:19100` |
```

**Centralized URL single-source** — secondary analog `docs/xpay-guide-th.md` lines 7-15 (one table holding every service URL, so all later docs point at it):

```markdown
| บริการ | เปิดใช้งาน | ใช้ทำอะไร |
|---|---|---|
| xPay Payment Hub | [แดชบอร์ด xPay](https://10.252.1.2:18080/dashboard) | จัดการแอป ผู้ให้บริการ และรายการชำระเงิน |
```

CONTEXT requirement: "Staging URL placeholder should be centralized (one doc line) so phases 8–11 all reference the same source." Executed-evidence block style from OPERATIONS-RUNBOOK lines 82-91:

```
$ docker compose --env-file deploy/staging.env -f deploy/docker-compose.staging.yml config
exit=0            # name: xpay-staging, published "18081"/"19100", volume xpay-staging-data
```

---

### Gate-run evidence record (test report/evidence, batch)

**Analog:** `.re/round2/closure-matrix.md` (136 lines, 43-row Round 2 matrix) + `.re/round2/evidence/gat-03-per-gate-verdicts.md` (per-gate G09–G18 verdict table).

**Verdict legend** (closure-matrix lines 9-13) — reuse verbatim; matches AGENTS.md verdict set:

```markdown
| สถานะ | นิยาม |
| --- | --- |
| **PASS** | acceptance พิสูจน์แล้วด้วยคำสั่ง+exit+output/log ที่อ้างเปิดอ่านได้ |
| **FAIL** | มีการรันแล้วผลล้ม (มี exit/ผล ที่ไม่ผ่าน) |
| **BLOCKED** | มีสิ่งกั้นภายนอกที่ระบุได้ในหลักฐาน: D-number / phase ยังไม่สร้าง / ... |
| **NOT_APPLICABLE** | ไม่อยู่ในขอบเขต หรือยังไม่มี code ให้ test (มีเหตุผลราย gate) |
```

**Row schema** (closure-matrix line 31) — command + exit + output column is the ENV-02 requirement:

```markdown
| ID | งานที่ต้องปิด | acceptance | คำสั่ง+exit+output/log | สถานะ | owner/dependency | next action |
| --- | --- | --- | --- | --- | --- | --- |
| ENV-02-1 | smoke-sqlite | `SMOKE OK` + exit 0 | [รัน] `env -u XPAY_TEST_POSTGRES_URL XPAY_SMOKE_SQLITE_ONLY=1 bash scripts/smoke.sh` → exit=0, log `...` | PASS | — | — |
```

**Evidence standard** (closure-matrix line 78):

```markdown
มาตรฐานหลักฐาน: ทุกแถว PASS มีช่อง evidence ที่ชี้ไป (ก) คำสั่ง+exit ที่รันจริง
หรือ (ข) ไฟล์ log/evidence ที่บันทึกคำสั่ง+exit ไว้ — pointer เปิดอ่านได้
```

**Honest-gap phrasing** (gat-03 lines 10-12) — copy when a gate lacks evidence:

```markdown
- ไม่มีหลักฐานสำหรับจุดใดในตาราง → เขียน **"ไม่มีหลักฐาน"** ตรง ๆ ไม่เดา ไม่เติมตัวเลข
```

**⚠ Placement caveat:** `.re/` is gitignored (`.gitignore:27:.re/`, proven by closure-matrix X-06 row). CONTEXT locks "Checklists live in-repo under `docs/` so they version with the code." If ENV-02 evidence must version with the repo, put the record under `docs/` and follow `docs/UAT-GUIDE.md` §7 results-table style (lines 467-488: `| # | ชุด | exit (รายงาน) | passed/failed (รายงาน) | สถานะตรวจซ้ำ | log path |`) instead of `.re/` placement.

---

### Local demo reproduction section (doc, request-response walkthrough)

**Analog:** `docs/quickstart.md` (230 lines) — CONTEXT: "Local demo = repo `make dev`-style hub + checkout simulator + `examples/payment-tester` per `docs/quickstart.md`". Copy its numbered-steps-with-time-estimates structure:

**Env bootstrap block** (lines 29-38) — the canonical local-hub env:

```bash
cat > .env <<EOF
XPAY_ENV=development
XPAY_BASE_URL=http://localhost:8080
XPAY_MASTER_KEY=$(head -c32 /dev/urandom | base64)
XPAY_DEV_SKIP_2FA=true
XPAY_ALLOW_PRIVATE_WEBHOOKS=true
EOF
./bin/xpay
```

**Structure to mirror:** `## 1. Get the binary (1 minute)` … `## 7. Make a payment` (curl with `Idempotency-Key`, minor-unit amount `49900`), `## 9. Try the awkward cases` (simulator buttons table, lines 183-190), `## Reset and clean up` (lines 209-212), and the closing gate pointer (lines 229-230):

```markdown
* This whole flow, scripted: `bash scripts/smoke.sh` builds the binary and
  does what this page describes, against the real thing, in under a minute.
```

The ENV-03 section should additionally cover `examples/payment-tester` — command pattern from `docs/UAT-GUIDE.md` §5 F12 (lines 401-411): hub env vars → `./bin/xpay &` → `cd examples/payment-tester && cp .env.example .env` → `go run .` → manual flow checks, with port-occupancy warning (8080 may be taken; plan a backup port — UAT-GUIDE §10.8).

---

### Optional `scripts/uat-gates.sh` / Makefile target (script, batch gate runner)

**Analog:** `scripts/smoke.sh` (124 lines) — only if the discretion choice is to wire ENV-02 gates behind one command; otherwise skip (v1 = checklists run by hand + existing smoke/CI per owner option 1).

**Shell skeleton** (lines 13-14, 110-124):

```bash
#!/usr/bin/env bash
# header comment: what it builds, what it drives, how to run it
set -euo pipefail
cd "$(dirname "$0")/.."

...
if [ "${XPAY_SMOKE_POSTGRES_ONLY:-}" = 1 ]; then
	: "${XPAY_TEST_POSTGRES_URL:?Set the PostgreSQL test URL}"
else
	run_one sqlite
fi
...
echo "smoke: all runs passed"
```

**Per-gate evidence convention** (from `docs/UAT-GUIDE.md` §5, line 278 and §8.2) — every gate invocation appends its exit:

```bash
bash scripts/smoke.sh; echo "exit=$?"
```

**Makefile wiring alternative** — existing targets to chain (Makefile lines 57, 65, 120): `test:` → `go test -race -timeout 30m ./...`, `test-all: test test-pg`, `ci:`. A new target would follow the same `name: deps` + recipe style; note `Makefile:130-137` `make kill` pkill hazard documented in UAT-GUIDE §4.4.

**Parallelism/port constraints to document if wiring** — UAT-GUIDE §4.3 (lines 253-258): suites sharing `web/static/dashboard` + `cmd/xpay-home/dist` build outputs must not run concurrently; `e2e-full` runs alone.

## Shared Patterns

### Evidence discipline (applies to ALL files in this phase)
**Source:** `AGENTS.md` ("Report every check as PASS only with executed evidence: the exact command, its exit code, and its output") + `docs/UAT-GUIDE.md` §8.2 + closure-matrix evidence standard (line 78).
```markdown
ทุกชุด/ทุก gate ต้องบันทึก: (1) คำสั่งจริง copy-paste ได้, (2) exit code จริง,
(3) output/สรุปจริง, (4) path ของ log — PASS เท่านั้นเมื่อมีหลักฐาน 3 ชิ้นนี้
```

### No fabrication / honest gaps
**Source:** `docs/UAT-GUIDE.md` §8.3 (lines 509-513), `.re/round2/evidence/gat-03-per-gate-verdicts.md` lines 10-12, `AGENTS.md` hard constraint.
```markdown
- ห้ามแก้ไขแต่งตัวเลข หรือปั้นผลเทส
- ไม่มีหลักฐาน → เขียน "ไม่มีหลักฐาน" / "ยังไม่รัน" ตรง ๆ ไม่เดา
```

### Redaction before sharing logs
**Source:** `docs/UAT-GUIDE.md` §8.1 (lines 497-501) — same sed as `scripts/e2e-full.sh:41`; apply to any log excerpt that leaves the machine:
```bash
sed -E 's/(pmx_(test|live)_(sk|pk)_|whsec_)[A-Za-z0-9+\/_=-]+/[redacted]/g; s#postgres(ql)?://[^[:space:]]+#[redacted PostgreSQL URL]#g; s/("setup_code":")[^"]+/\1[redacted]/g' raw.log > safe.log
```

### Doc link conventions (enforced by tests — applies to every new `docs/*.md`)
**Source:** `docs/docs_links_test.go` (119 lines):
- Every markdown link in `docs/*.md` must point at a real file; anchors must match a heading slug or an explicit `<a id="...">` (lines 44-87). Broken link = failing `go test ./docs/`.
- Non-Latin headings (Thai) cannot be slug-matched reliably → use explicit anchors, as UAT-GUIDE does (lines 15-16, 51-52):
```markdown
<a id="user-demo"></a>
## สำหรับผู้ทดสอบ · เปิดเดโมฝาก–ถอน
```
- Test `init()` chdirs to repo root (lines 114-119), so link paths are repo-relative from `docs/`.
- The test comment (lines 15-17) explicitly names `docs/UAT-GUIDE.md` as the non-Latin-heading precedent.

### Thai doc structure (applies to checklist + staging docs)
**Source:** `docs/xpay-guide-th.md` + `docs/UAT-GUIDE.md`: numbered `## N. heading` sections, service-URL table up top, `ข้อห้าม`/scope block before steps, troubleshooting `| อาการ | วิธีตรวจ |` table at the end, links to related docs inline.

### No secrets / no production in docs
**Source:** `AGENTS.md` hard constraints + `docs/OPERATIONS-RUNBOOK.md` §3 (lines 174-187): real values only in gitignored files; tracked docs carry placeholders only; "no production credentials belong in any file it names" (runbook lines 8-9).

## No Analog Found

| File | Role | Data Flow | Reason |
|---|---|---|---|
| (none) | — | — | All five target files have strong analogs; this phase is documentation/tooling over an existing pattern-rich repo |

## Metadata

**Analog search scope:** `docs/` (UAT-GUIDE, xpay-guide-th, OPERATIONS-RUNBOOK, quickstart, docs_links_test, workflows_test), `.re/round2/` (closure-matrix, evidence/), `scripts/` (smoke.sh), `Makefile`
**Files scanned:** 8 read in full (+ Makefile target index, `.re/round2/evidence/` listing)
**Pattern extraction date:** 2026-12-12
