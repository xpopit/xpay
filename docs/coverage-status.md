# Coverage measurement — 18 October 2026

This is a measured snapshot from the comprehensive documentation work, not a claim that the repository meets its 100% target. The reports include production files that tests do not execute. Generated local HTML/profile artifacts are ignored by Git; rerun the commands below to inspect current results.

## Rerun — 14 December 2026 (coverage-frontend-rerun)

The frontend coverage gate was rerun while the machine was idle (load average 2.04/2.73/3.16 before the first run and 3.82/3.00/3.21 at the end of the second, versus the ~200+ load that previously crashed coverage workers). The suite completed both times and failed on thresholds, not on workers:

```sh
bun run --cwd frontend coverage:frontend   # exit 1
```

| Metric | Measured | Threshold (frontend/vitest.config.ts:20-24) |
|---|---|---|
| Statements | 90.67% | 100 |
| Branches | 85.47% | 100 |
| Functions | 89.65% | 100 |
| Lines | 91.08% | 100 |

Largest frontend gaps in this run: `components/ui/card.tsx`, `components/ui/separator.tsx`, `components/ui/textarea.tsx`, `dashboard/src/main.tsx`, and `home/src/main.tsx` at 0%; `components/ui/dropdown-menu.tsx` 40%; `dashboard/src/runtime.tsx` 68.3%; `dashboard/src/render.tsx` 79.65%. The thresholds were not lowered and no config was changed. Reaching 100% needs owner input: add tests for the uncovered files, or revise the target.

## Results

| Suite | Measured result | Target |
|---|---|---|
| Go, cross-package statements | 85.1411% (22937/26940) | 100% |
| Frontend unit statements | 34.62% | 100% |
| Frontend unit branches | 36.87% | 100% |
| Frontend unit functions | 36.25% | 100% |
| Frontend unit lines | 34.66% | 100% |
| Python signed receiver, statements and branches | 100% (70 statements, 18 branches) | 100% |

All Go package tests passed in the final cross-package run; the coverage command returned nonzero because the target was not met. PostgreSQL was not available for this local run, so conditional PostgreSQL paths were not exercised. Browser checks passed separately; their execution is not folded into the Vitest unit percentage. Shell workflow line coverage is not measured.

The documentation catalog and homepage demo have 100% unit statement/branch/function/line coverage in this snapshot. This is a limited component-level result, not repository-wide completion.

## Largest Go gaps

| Package | Statement coverage | Uncovered statements |
|---|---|---|
| `internal/dashboard` | 83.04% | 688 |
| `internal/subscriptions` | 75.92% | 456 |
| `internal/store` | 85.27% | 387 |
| `internal/cli` | 81.23% | 195 |
| `internal/invoice` | 86.20% | 195 |
| `connectors/simulator` | 81.57% | 181 |
| `internal/core` | 87.26% | 112 |
| `connectors/zoho` | 84.68% | 106 |
| `pkg/hub` | 81.57% | 87 |
| `connectors/payu` | 83.62% | 87 |
| `connectors/razorpay` | 85.96% | 75 |
| `connectors/whop` | 83.66% | 75 |

## Remaining work

Add behavioral tests for dashboard actions and errors, subscription renewal/mandate failure paths, database errors and PostgreSQL behavior, provider transport/verification failures, and CLI entrypoints. Frontend gaps include dashboard runtime/render/bootstrap behavior and website bootstrap/theme behavior. Exercise them without excluding the files, weakening assertions, or substituting route counts for code coverage.

## Reproduce

```sh
bun run --cwd frontend coverage:go
bun run --cwd frontend coverage:frontend
```

Both commands enforce the 100% target and currently fail their coverage gate. See [testing and coverage](testing.md) for baseline collection, PostgreSQL configuration, browser checks, and report locations.

The Python receiver can be checked with the `coverage` development tool, installed in your own development environment:

```sh
python3 -m coverage run --branch --source=receiver -m unittest discover -s examples/webhook-receiver -p 'test_*.py'
python3 -m coverage report --fail-under=100
```
