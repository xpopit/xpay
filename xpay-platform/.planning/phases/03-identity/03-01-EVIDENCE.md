# 03-01 evidence — Phase 03 remainder

*Slice-by-slice evidence for [03-01-PLAN.md](03-01-PLAN.md). Entry criterion
met 2026-12-11 (candidate fully merged to `origin/main`, `0a624685` +
`4e6ae2ac`).*

## Slice 1 — auth route contracts (2026-12-11)

Branch `feat/phase03-auth-contracts` (off `main` @ `4e6ae2ac`), commit
**`a3ecabb6`** (4 files, +420/−39). Delivered:

- **openapi.yaml** — the five identity routes wired with shapes taken from
  the implementation, not invented: `POST /auth/register` (201
  `{user, confirm_token}`, 403 role-gate, 409 e-mail, 422 weak/invalid),
  `/auth/confirm` (200 `{user, activate_token}`, 401),
  `/auth/activate` (201/200 idempotent `ActivationResult` incl.
  `tenant_id`/`first_activation`, 401/409), `/auth/login` and
  `/auth/refresh` (200 `TokenResponse`, 401/403) — all `security: []`
  (public), new `auth` tag, component schemas `User`, `ActivationResult`,
  `TokenResponse`. 26 paths total.
- **Contract bug fixed en route**: `docs/openapi.yaml` contained a duplicate
  YAML key `/tenants/{tenant_id}/members` (GET block from plan 01, POST
  block from plan 04) — YAML last-wins silently **dropped the GET**
  declaration. The two are now merged under one path item (verified by
  re-parsing: `get` + `post` both present).
- **schema.graphql** — `User` type + `me: User!` query; the header comment
  that said "exact auth directives are fixed by the identity design" now
  states them: Bearer session established by `POST /auth/login`, rotation
  by `/auth/refresh` (reuse revokes family), 401 before any field resolves,
  object-level scoping per §30.
- **graphql handler** — resolves `{ me { … } }` (pretty **and** minified
  `{me{id}}`) to the caller's own profile; anonymous → 401.

### Gates (commands, exit codes)

| # | Gate | Command | Exit | Result |
| --- | --- | --- | --- | --- |
| 1 | fmt | `cargo fmt --all --check` | **0** | no diff |
| 2 | clippy | `cargo clippy --workspace --all-targets -- -D warnings` | **0** | `Finished 'dev' profile … in 2.59s` |
| 3 | SQLite | `cargo test --workspace` | **0** | **72 tests passed, 0 failed** (contract 16 → **17**: `graphql_me_returns_session_profile` proves REST/GraphQL parity, minified query, anonymous 401) |
| 4 | PG serial | `XPAY_TEST_PG_URL=…@127.0.0.1:32814/paymux cargo test -p xpay-db -- --test-threads=1` | **0** | 30 tests, 6 binaries ok (no db changes this slice; recorded for completeness) |
| 5 | openapi parse | `yaml.safe_load` after edits | — | 26 paths; `/tenants/{tenant_id}/members` has **both** `get` and `post`; `/auth/*` ×5 present; `User`/`ActivationResult`/`TokenResponse` schemas present |

Not run this slice: browser E2E/G19 (no UI), stack rebuild (no runtime
behaviour changed — contract/handler additions only; the `me` handler is
covered by the in-process contract test).

## Slice 2 — TOTP MFA (2026-12-11)

Same branch `feat/phase03-auth-contracts`, commit **`70000ff1`** (10 files,
+1069/−2). Delivered:

- **`xpay-domain/src/mfa.rs`** — RFC 4648 base32, RFC 4226 HOTP core,
  RFC 6238 TOTP (SHA-1, 6 digits, 30 s, ±1-step window), `otpauth://` URI,
  160-bit secret generation. Pinned by the **RFC 6238 Appendix B vectors**
  (truncated to the RFC-default 6-digit mode — T=59 → `287082` = HOTP
  counter 1, which cross-pins the HOTP core) plus window/rejection and
  full-loop round-trip tests: **17 domain tests**.
- **`0007_mfa.sql`** — `users.totp_secret` + `users.totp_confirmed_at`
  (enabled only after confirm; a lost setup can never lock anyone out).
- **Login challenge** — confirmed MFA turns `POST /auth/login` into
  `{mfa_required, mfa_token, expires_in: 300}` with **no tokens**.
- **Routes** — `/auth/mfa/setup` (secret + otpauth URI once),
  `/auth/mfa/confirm` (valid code enables), `/auth/mfa/disable` (valid code
  required — a stolen session cannot strip the factor),
  `/auth/mfa/verify` (public; the single-use challenge is consumed
  **before** the code is checked, one generic 401 for every failure mode)
  → normal access + refresh.
- **openapi** — four MFA paths (`bearerAuth` on the three authenticated
  ones, `security: []` on verify), `MfaChallenge` schema, login 200 =
  `oneOf [TokenResponse, MfaChallenge]`. 30 paths total.
- **Contract test** `mfa_lifecycle_end_to_end` (17 → **18**): setup →
  wrong-code 401 → real-code enable → re-setup 409 → challenged login with
  no tokens → wrong code kills the challenge (single-use, right code
  afterwards still 401) → fresh challenge + right code → `/me` works →
  replay 401 → wrong-disable 401 → disable → plain login again →
  confirm-without-setup 409. Codes are computed through the domain at
  runtime (no flaky hard-coded digits); wrong codes are chosen outside the
  ±1 window deterministically.

### Gates (slice 2)

| # | Gate | Command | Exit | Result |
| --- | --- | --- | --- | --- |
| 1 | fmt | `cargo fmt --all --check` | **0** | no diff |
| 2 | clippy | `cargo clippy --workspace --all-targets -- -D warnings` | **0** | after one `manual_div_ceil` fix in `mfa.rs` |
| 3 | SQLite | `cargo test --workspace` | **0** | **78 tests passed, 0 failed** (domain 17, contract 18, …) |
| 4 | PG serial | `XPAY_TEST_PG_URL=… cargo test -p xpay-db -- --test-threads=1` | **0** | 30 tests (0007 applies on PG17 inside every fixture) |

## Slice 3 — password-reset delivery by e-mail (2026-12-11)

Same branch `feat/phase03-auth-contracts`, commit **`f5743e05`** (6 files,
+778/−129). Delivered:

- **One mail seam for the owner's channel**: `AppState.mail`
  (`crate::mailer::Mailer`) with `SmtpMailer` (`XPAY_SMTP_*`, STARTTLS —
  moved from `EmailNotifier`) and `DevMailer` (records every message in
  shared memory so tests can read tokens; logs envelope only).
  `InviteNotifier`/`EmailNotifier` folded into it — invites and resets
  now share the single e-mail channel the owner chose.
- **`POST /auth/password-reset/request`** — always `202` with an
  **identical body** for known and unknown addresses (no e-mail
  enumeration); existing accounts get a single-use 1-hour token (hashed at
  rest) delivered by e-mail; delivery failures never change the response.
- **`POST /auth/password-reset/confirm`** — password policy checked
  **before** the token is touched (422 consumes nothing), then **one
  transaction**: guarded single-use consume → password update → revoke
  every refresh-token family. Already-issued access tokens expire
  naturally within 15 minutes — recorded in openapi, not hidden.
- **openapi** — both paths (32 total) with the enumeration/revocation
  semantics spelled out.
- **Contract test** 18 → **19** (`password_reset_email_flow`):
  anti-enumeration (bodies equal, no token in response), mail capture +
  token extraction from the delivered body, weak password 422 without
  consuming, garbage 401, old password dead / new password live, the
  pre-reset refresh token revoked, replay 401, aged (expired) token 401.
  Plus mailer unit tests (DevMailer sink + shared clone, SmtpMailer
  env-absent).

### Gates (slice 3)

| # | Gate | Command | Exit | Result |
| --- | --- | --- | --- | --- |
| 1 | fmt | `cargo fmt --all --check` | **0** | no diff |
| 2 | clippy | `cargo clippy --workspace --all-targets -- -D warnings` | **0** | after one stray `////` doc-slash fix |
| 3 | SQLite | `cargo test --workspace` | **0** | **80 tests passed, 0 failed** (contract 19, domain 17, …) |
| 4 | PG serial | `XPAY_TEST_PG_URL=… cargo test -p xpay-db -- --test-threads=1` | **0** | 30 tests |

## Slice 4 — KYC/risk + freeze/recovery (2026-12-11) — LAST SLICE

Same branch `feat/phase03-auth-contracts`, commit **`8d79cdcc`** (9 files,
+1565/−1). Shipped **TEST-DATA ONLY** while D06 is open (03-01-PLAN): no
identity documents are stored or verified — `kyc_status` is a workflow
state and every transition lands in `risk_events` with actor + reason.

- **`0008_kyc.sql`** — `users.kyc_status`
  (`unsubmitted|pending|approved|rejected`) + `risk_events` audit table
  (action, from/to, reason, actor, tenant).
- **`xpay-db/src/risk.rs`** — submit (`unsubmitted|rejected → pending`,
  audited); reasoned operator decisions (`pending → approved|rejected`,
  audited); tenant-scoped pending queue; audited **freeze** (member-only
  target, no self-freeze, already-frozen 409, previous status recorded);
  audited **recovery with maker-checker enforcement** — the unfreezing
  operator must differ from the freezer in the last freeze event (403
  otherwise) and the recorded previous status is restored; event listing.
- **`xpay-api/src/risk.rs`** — `POST /kyc/submit`,
  `GET /admin/kyc/queue`, `POST /admin/kyc/{id}/decision`
  (UserAdminWrite + mandatory reason), `POST /risk/freeze|unfreeze/{id}`
  (reason required), `GET /risk/events` (UserAdminRead or AuditRead) — all
  scoped to the active tenant, non-members hidden as 404.
- **openapi** — six paths (**38 total**) documenting maker-checker and
  test-data semantics.
- **Contract test** 19 → **20** (`kyc_risk_freeze_recovery_lifecycle`):
  submit/double-submit/queue/approve/reject/resubmit, reason 422,
  customer-decision 403, non-member target 404, freeze gates (empty
  reason/self-freeze/outsider), frozen login 403 + dead session 409,
  double-freeze 409, **same-operator recovery 403 → second-operator
  recovery 200**, not-frozen 409, audit-trail contents (reasons + distinct
  recovery actor), customer 403 on the trail — plus a db-level KYC test
  running on **both engines**.
- **Bugs found and fixed en route**: heredoc-injected `\` produced literal
  backslashes inside SQL continuations (`unrecognized token: "\"` — 15
  sites); a cross-test race on `ALLOW_ROLE_ON_REGISTER` (set once for the
  binary, never cleared, documented); two documented
  `too_many_arguments` allows on the event insert.

### Gates (slice 4)

| # | Gate | Command | Exit | Result |
| --- | --- | --- | --- | --- |
| 1 | fmt | `cargo fmt --all --check` | **0** | no diff |
| 2 | clippy | `cargo clippy --workspace --all-targets -- -D warnings` | **0** | after two documented allows |
| 3 | SQLite | `cargo test --workspace` | **0** | **82 tests passed, 0 failed** (contract 20, domain 17, db tenancy 6, …) |
| 4 | PG serial | `XPAY_TEST_PG_URL=… cargo test -p xpay-db -- --test-threads=1` | **0** | 30 tests — 0008 applies on PG17; the new KYC db test ran on both engines |

## Phase 03 remainder — COMPLETE (all four slices)

| Slice | Commit | Delivered |
| --- | --- | --- |
| 1. Auth route contracts | `a3ecabb6` | openapi `/auth/*` ×5 + GraphQL `me` + duplicate-YAML fix |
| 2. TOTP MFA | `70000ff1` | RFC 6238 domain + challenged login + setup/confirm/disable/verify |
| 3. Password reset (e-mail) | `f5743e05` | unified mailer seam, anti-enumeration request, single-tx confirm + refresh revocation |
| 4. KYC/risk (test-data) | `8d79cdcc` | queue, reasoned decisions, audited freeze, maker-checker recovery |

Still blocked (unchanged): **invoice issuance/capture = D06** — asked a
**fourth through eleventh** times on 2026-12-11 (three concrete options
each: demo issuance without capture / full D06 approval / stay blocked);
**no answer any time**, so the money gate stays untouched and no invoice
code exists, by design. Branch
`feat/phase03-auth-contracts` not pushed (no order).

## D06 (invoice issuance/capture) — asked twelve times, then ANSWERED

Asked in-session from the third through twelfth time on 2026-12-11 with
three options (demo issuance / full approval / stay blocked). On the
**twelfth** ask the owner answered: **"ปลดออก invoice แบบ demo"** —
partial approval recorded in both decision registers. Demo invoice
issuance was delivered the same day as plan 14-06
(`feat/billing-invoices-demo` @ `39b5b92e`, evidence
[14-06-EVIDENCE.md](../14-multi-tenant-saas/14-06-EVIDENCE.md));
**full D06 (real-money capture) remains open** — the approval explicitly
excludes it.
