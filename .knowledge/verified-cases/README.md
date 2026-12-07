# Verified Cases Knowledge

Seed cases with evidence. Each case states what was read or run and where the claim came from. Claims were validated against the source files during seeding; the environment case lists the exact commands executed and their outputs.

No credentials, secrets, or customer data. Date column uses the knowledge-base seed date (2026-12-06); the environment commands in VC-002 were executed while this file was written (session date 2026-12-07 per system clock).

## Index

| ID | Title | Source | Date |
| --- | --- | --- | --- |
| VC-001 | Phase 00 G01 code-index baseline: 1692 + 1688 file candidates | `xpay-platform/docs/GAP-ANALYSIS.md` | 2026-12-06 |
| VC-002 | Host toolchain and container environment facts | session commands (outputs below) | 2026-12-06 |

## Entries

### VC-001 — Phase 00 G01 code-index baseline: 1692 + 1688 file candidates

Phase 00 repository audit indexed both baselines with a local SQLite FTS5 index (per-file SHA-256, count check). Candidate counts from `xpay-platform/docs/GAP-ANALYSIS.md:7-10`:

| Repository | HEAD | Candidates | Indexed text | Exclusions |
| --- | --- | ---: | ---: | --- |
| xPay | `a53be7cd8269c77087eee30c0656ca2dfdb1ca69` | 1692 | 1663 | 24 binary, 4 secret/runtime, 1 gitlink |
| paymux-thai | `f49ed7b2c0c1383b0bb3a53b4cab405937990e08` | 1688 | 1659 | 25 binary, 4 secret/runtime |

Gate status from `xpay-platform/docs/GAP-ANALYSIS.md:12`: "G01 has local execution evidence. G02-G18 have yet to run." The full-text index was temporary; no AutoPeer or SurrealDB references existed in the indexed baseline outside the new brief and plan, and neither AutoPeer manual was in the repository (both were read from the connected Drive; provider credentials and production data were excluded).

Validation performed during seeding (read-only):

- `grep -n "G01\|1692\|1688" xpay-platform/docs/GAP-ANALYSIS.md` returned lines 3, 9, 10, 12 with the numbers above.
- `git log --oneline -3` at `/Volumes/M2_1TB/xdev/xPay` showed `a53be7c docs: map existing codebase` at seed time, matching the xPay HEAD recorded in the table. Re-checked 2026-12-07: HEAD has since moved to `c8e3bc22 docs(quick-261207-051): fill persistent task state gaps — checkpoint, owner decisions, INV-09, resume proof`; the table records the Phase 00 baseline commit, not the live HEAD.

### VC-002 — Host toolchain and container environment facts

Commands executed and raw outputs (captured with exit codes; also saved to `/tmp/pnpm_raw.log`, `/tmp/bun_raw.log`, `/tmp/cargo_raw.log` during the run):

| Fact | Command | Result |
| --- | --- | --- |
| Host cargo broken (dangling Homebrew symlink) | `ls -la /opt/homebrew/bin/cargo` | `cargo -> ../Cellar/rust/1.96.1/bin/cargo`, but `ls /opt/homebrew/Cellar/rust/` returns `No such file or directory`; `cargo --version` exits 127 (`zsh:3: command not found: cargo`) |
| Host rustc broken (same dangling Cellar target) | `/opt/homebrew/bin/rustc --version` | `zsh:3: no such file or directory: /opt/homebrew/bin/rustc` |
| Host go WORKS (correction to the original claim) | `go version` | `go version go1.27.4 darwin/arm64`, exit 0 — the Homebrew symlink `/opt/homebrew/bin/go -> ../Cellar/go/1.27.4/bin/go` resolves; the original "go is a broken dangling symlink" claim does NOT hold as verified |
| Docker available | `docker --version` | `Docker version 29.4.0, build 9d7ad9f` |
| Compose available | `docker compose version` | `Docker Compose version v5.1.2` |
| Container images present for gate runs | `docker images --format ... \| grep -E 'rust\|golang\|postgres'` | `rust:1-bookworm`, `golang:1.25-bookworm`, `arm64v8/golang:1.25-bookworm`, `10.252.1.2:5000/cmms/golang:1.25-bookworm`, `postgres:17-alpine` |
| bun unavailable | `bun --version` | exit 127, `zsh:3: command not found: bun`; `/Users/xpop/.bun/bin` contains only pm2-related binaries |
| pnpm broken via corepack | `pnpm --version` | exit 1, raw error: `Error: Cannot find module '/Users/xpop/.cache/node/corepack/v1/pnpm/12.26.0/bin/pnpm.cjs'` (Node.js v24.23.0 MODULE_NOT_FOUND) |

Operational rule recorded from these facts: run all Rust gates in the `rust:1-bookworm` container and all Go gates in the `golang:1.25-bookworm` container (host cargo/rustc are unusable; host go happens to work today but the container path is the reproducible fallback). Host bun and pnpm cannot be used; frontend/package-manager work must go through containers or CI.

Note: the golang container tag is 1.25 while the legacy repo declares Go 1.27.4 (`go.mod`) — pick the container deliberately per gate.
