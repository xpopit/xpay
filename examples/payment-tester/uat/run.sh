#!/usr/bin/env bash
# WT7 UAT runner: builds the hub binary, then runs the scenario driver
# (examples/payment-tester/uat) against a fresh throwaway local instance.
#
#   bash examples/payment-tester/uat/run.sh
#
# From examples/payment-tester:  bash uat/run.sh
# Exit code: 0 when every scenario passes, 1 otherwise.
set -euo pipefail

cd "$(dirname "$0")/.."          # examples/payment-tester
ROOT="$(cd ../.. && pwd)"        # repo root

if [ ! -x "$ROOT/bin/paymux" ]; then
	echo "==> building bin/paymux (go build, no frontend)"
	(cd "$ROOT" && go build -o bin/paymux ./cmd/paymux)
fi

echo "==> running UAT scenarios"
go run ./uat -repo "$ROOT" -fixtures uat/fixtures -out uat/results.json
