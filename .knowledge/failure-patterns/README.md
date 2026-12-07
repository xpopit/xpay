# Failure Patterns Knowledge

Seed patterns for recurring failure modes and the handling rules that go with them. Each pattern links to the verified case that supplied its evidence.

No credentials, secrets, or customer data. Date column uses the knowledge-base seed date.

## Index

| ID | Title | Source | Date |
| --- | --- | --- | --- |
| FP-001 | Broken host toolchains — run Rust/Go gates in containers | VC-002 (session commands) | 2026-12-06 |
| FP-002 | corepack pnpm failure — host pnpm unusable, bun also missing | VC-002 (session commands) | 2026-12-06 |
| FP-003 | Always record raw error logs with every failure | seeding convention | 2026-12-06 |

## Entries

### FP-001 — Broken host toolchains: run Rust/Go gates in containers

Symptom: `cargo --version` / `rustc --version` fail with exit 127 or "no such file or directory" because `/opt/homebrew/bin/cargo` and `/opt/homebrew/bin/rustc` are dangling symlinks into a missing `/opt/homebrew/Cellar/rust/1.96.1` (verified in VC-002). Host `go` currently works (`go version go1.27.4 darwin/arm64`, exit 0), but the original audit claim treated both cargo and go as broken.

Fix: run Rust gates in `rust:1-bookworm` and Go gates in `golang:1.25-bookworm` (both images verified present via `docker images`; Docker 29.4.0 + Compose v5.1.2 available). Container runs are the reproducible path regardless of host state. Verify the image tag matches the toolchain version the gate expects (legacy repo declares Go 1.27.4; image tag is 1.25).

Evidence: VC-002.

### FP-002 — corepack pnpm failure: host pnpm unusable, bun also missing

Symptom: `pnpm --version` exits 1 with `Error: Cannot find module '/Users/xpop/.cache/node/corepack/v1/pnpm/12.26.0/bin/pnpm.cjs'` (Node MODULE_NOT_FOUND from a stale/missing corepack cache). `bun --version` exits 127 (`command not found`); `/Users/xpop/.bun/bin` holds only pm2 binaries.

Fix: do not trust host package managers in this environment — use containers or CI for install/test/build gates (the legacy frontend is Bun-based per `frontend/package.json`; Bun is unavailable on the host). If a tool must run on the host, reinstall it cleanly rather than patching the corepack cache ad hoc, and record the raw error first (see FP-003).

Evidence: VC-002.

### FP-003 — Always record raw error logs with every failure

Rule: every recorded failure must include the raw error output and the exit code, captured at the point of failure (e.g. `cmd > log 2>&1; echo "exit=$?"`), not a paraphrase. This is how VC-002 preserved the corepack MODULE_NOT_FOUND text, the dangling-symlink `ls -la` output, and the 127/1 exit codes, and it is what makes a failure pattern re-diagnosable later.

Without the raw log, a pattern entry degrades into hearsay and cannot be validated against anything (see the go claim in VC-002, which was corrected only because the command was re-run and its output captured).
