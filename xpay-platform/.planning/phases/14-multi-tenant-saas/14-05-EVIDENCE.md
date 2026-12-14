# 14-05 evidence — invite-token flow

*Executed 2026-12-11 on `/Volumes/M2_1TB/xdev/xPay-saas`, branch
`feat/multi-tenant-saas`. Companion to 14-01/14-02 evidence files.*

## Why this shipped without the owner's channel answer

Asked twice in-session (2026-12-10 and 2026-12-11) for the invite delivery
channel — no answer. The **invite-link pattern removes the dependency**: the
API returns the raw token **once** to the inviter (who forwards it
out-of-band), the DB stores only the SHA-256 hash, and system e-mail/SMS
delivery plugs into the `InviteNotifier` seam
(`DevNotifier` today — logs existence, never the token) whenever the owner
picks a channel. Same injectable pattern as `TxtResolver`.

## Code delivered

- `migrations/0006_invites.sql` — `tenant_invites` + unique `token_hash`
  + **partial unique index** `(tenant_id, email) WHERE status='pending'`
  (one pending invite per e-mail per tenant; valid on both engines).
- `xpay-db/src/tenancy.rs` — `create_invite` (role validation),
  `get_invite`/`get_invite_by_token_hash`/`list_invites`, `revoke_invite`
  (pending→revoked, tenant-scoped re-read, idempotent), `accept_invite`
  (single transaction: guarded `pending→accepted` flip — race-safe — then
  membership insert; e-mail must match or `InvalidToken`; already-accepted →
  `InvalidUserState` 409; existing membership → unique violation 409).
- `xpay-api/src/tenancy.rs` — `POST /tenants/{id}/invites` (owner/admin;
  token once + delivery note; already-member e-mail → 409; invalid role →
  422), `GET /tenants/{id}/invites` (owner/admin, **never serializes the
  hash**), `DELETE /tenants/{id}/invites/{invite_id}` (revoke; accepted →
  409 "remove the member instead"), `POST /invites/accept`
  (authenticated; one generic 401 for unknown/revoked/expired/mismatch — no
  oracle). `INVITE_TTL_SECONDS` = 7 days.
- `InviteNotifier` trait + `DevNotifier` on `AppState.notifier` — the
  owner-decided channel plugs in here.
- `docs/openapi.yaml` — 3 new paths (21 total).

## Tests

`contract.rs` **15 → 16** — `invite_flow_end_to_end`: invalid role 422;
create → token once (32 hex) + pending; listing contains neither the token
nor `token_hash`; duplicate pending 409; invite-to-existing-member 409;
wrong-e-mail redeem → 401; non-member (not yet accepted) list/create → 404;
member-but-not-admin list → 403; accept → 200 + membership visible in the
owner's member list + invitee's default tenant stays personal (personal
sorts first); double accept → 409; revoke → 200 then redeem → 401;
double revoke idempotent → 200; member create → 403; seeded-expiry redeem →
401; unknown token → 401.

## Gates (commands, exit codes)

| # | Gate | Command | Exit | Result |
| --- | --- | --- | --- | --- |
| 1 | fmt | `cargo fmt --all --check` | **0** | no diff |
| 2 | clippy | `cargo clippy --workspace --all-targets -- -D warnings` | **0** | `Finished 'dev' profile … in 1.99s` (one iteration fixed an unused binding in the new test) |
| 3 | SQLite | `cargo test --workspace` | **0** | **13 binaries, 68 tests passed, 0 failed** (67 + invite flow) |
| 4 | PG serial | `XPAY_TEST_PG_URL=…@127.0.0.1:32814/paymux cargo test -p xpay-db -- --test-threads=1` | **0** | **30 tests passed** — 0006 migration applies on PostgreSQL 17 inside every fixture |
| 5 | stack | `docker compose -p xpay-saas … build && up -d` | **0** | health **200**; `_sqlx_migrations` = **1–6** |
| 6 | live smoke | real HTTP against `http://127.0.0.1:18091` | **0** | table below |

### Live smoke (2026-12-11, isolated stack, PostgreSQL backend)

| Check | Expected | Actual |
| --- | --- | --- |
| create invite | pending + 32-char token | **pending**, token_len=32 |
| list invites | no token leak | **grep(token)=0**, count=1 |
| wrong e-mail redeems | 401 | **401** |
| first accept (right e-mail) | 200 accepted | **200** `{status: accepted, role: member}` |
| second accept of same token | 409 | **409** |
| owner's member list after accept | includes invitee | **[a, b]** |
| owner revokes pending invite | 200 | **200** |
| redeem after revoke | 401 | **401** |
| member (not admin) creates invite | 403 | **403** |

## Still open after this cycle (unchanged, honestly recorded)

- **D10 confirmation** (catalog prices + verify method): asked twice, no
  answer — provisional values stand; the catalog test asserts
  0/99900/299900 so any confirmed change fails loudly until deliberately
  updated. Swap path = one constant block (`xpay-db/src/billing.rs::PLANS`).
- **System invite/password-reset delivery**: channel + provider creds =
  owner decision; `InviteNotifier` is the plug point.
- **Invoice issuance/capture**: D06 (real-money enablement evidence).
- **push/merge** of `feat/multi-tenant-saas` (`b17dba22`, `e9df4ff3`, + this
  cycle's commit): owner order.
- **Phase 03 remainder**: owner candidate merge (03-01-PLAN entry criterion).


---

## Owner decisions executed (2026-12-11, part 2)

| Decision | Owner answer | Executed as |
| --- | --- | --- |
| D10 catalog + verify method | **Confirmed as provisional** | Registers updated (`docs/DECISIONS-REQUIRED.md`, `.planning/` copy, repo index); values already code + test-locked (0/99900/299900, TXT scheme) — no code change |
| Invite delivery channel | **E-mail** | `EmailNotifier` (lettre, `tokio1-rustls`, STARTTLS; `XPAY_SMTP_HOST/PORT/USERNAME/PASSWORD`, `XPAY_EMAIL_FROM`, `XPAY_APP_BASE_URL`; dev fallback when unconfigured; send failure never undoes the invite) + pure `invite_email_body` unit tests — commit `e1051d54`, gates fmt 0 / clippy 0 / SQLite **71/71** / PG **30/30** |
| Push/merge `feat/multi-tenant-saas` | **Push + merge to main** | merged `4e6ae2ac` (24 files, +6470/−193, no conflicts); merged tree re-verified fmt 0 / clippy 0 / **71/71** before push; `git push origin main` → `0ddf2b58..4e6ae2ac`, branch pushed as new remote ref; `ls-remote` confirms both |
| Candidate merge (Phase 03 unblock) | **Merge now** | `r2-usable` merged `0a624685` (only `758cc031` was missing from `origin/main`); 03-01-PLAN entry criterion marked MET; password-reset channel wait resolved (= e-mail) |

Still blocked after this round: **invoice issuance/capture (D06)** — real-money
enablement evidence, untouched by design. Phase 03 remainder is now
unblocked and is the next work item (contracts slice first, per 03-01-PLAN).
