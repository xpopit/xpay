#!/usr/bin/env bash
# Go hub browser and payment lifecycle smoke suites on both database engines.
set -euo pipefail
umask 077
cd "$(dirname "$0")/.."
root=$(pwd -P)
thai="$root/paymux-thai"
pin=$(git rev-parse HEAD:paymux-thai)
[[ "$(git -C "$thai" rev-parse --show-toplevel)" == "$thai" ]] &&
  [[ "$(git -C "$thai" rev-parse HEAD)" == "$pin" ]] || {
    echo "Initialize paymux-thai at the parent checkout's pinned commit before running E2E" >&2
    exit 1
  }

for command in bun go python3; do command -v "$command" >/dev/null; done
unset DOCKER_HOST PAYMUX_TEST_POSTGRES_URL PAYMUX_REQUIRE_PG PAYMUX_SMOKE_SQLITE_ONLY PAYMUX_SMOKE_POSTGRES_ONLY PAYMUX_THAI_TEST_ANDROID
export E2E_DOCKER_CONTEXT=${E2E_DOCKER_CONTEXT:-orbstack}
results=$(mktemp -d "${TMPDIR:-/tmp}/paymux-e2e-full.XXXXXX")
report="$results/summary.tsv"
printf 'Parent commit: %s\nThai commit: %s\n' "$(git rev-parse HEAD)" "$pin" > "$results/revisions.txt"
printf 'repo\tbackend\tscenario\texit\tlog\n' > "$report"
printf 'E2E results: %s\n' "$results"
failed=0
export E2E_PG_CONTAINER=
cleanup() {
  if [[ -n $E2E_PG_CONTAINER ]]; then
    docker --context "$E2E_DOCKER_CONTEXT" container stop "$E2E_PG_CONTAINER" >/dev/null 2>&1 || true
    E2E_PG_CONTAINER=
  fi
}
trap cleanup EXIT
trap 'exit 130' INT
trap 'exit 143' TERM

run() {
  local backend=$1 scenario=$2 status=0 raw log
  shift 2
  raw="$results/$repo-$backend-$scenario.raw"
  log="$results/$repo-$backend-$scenario.log"
  "$@" > "$raw" 2>&1 || status=$?
  sed -E 's/(pmx_(test|live)_(sk|pk)_|whsec_)[A-Za-z0-9+\/_=-]+/[redacted]/g; s#postgres(ql)?://[^[:space:]]+#[redacted PostgreSQL URL]#g; s/("setup_code":")[^"]+/\1[redacted]/g' "$raw" > "$log"
  unlink "$raw"
  printf '%s\t%s\t%s\t%s\t%s\n' "$repo" "$backend" "$scenario" "$status" "$log" | tee -a "$report"
  if [[ $status != 0 ]]; then failed=1; fi
  return "$status"
}

# Keep the browser state and ports private to this run, including the
# dashboard's diagnostic listener, which is the public port plus 100.
browser_ports() {
  python3 - <<'PY'
import socket
from contextlib import ExitStack
with ExitStack() as stack:
    home = stack.enter_context(socket.socket())
    home.bind(("127.0.0.1", 0))
    while True:
        with socket.socket() as dashboard, socket.socket() as diagnostics:
            dashboard.bind(("127.0.0.1", 0))
            port = dashboard.getsockname()[1]
            if port > 65435:
                continue
            try:
                diagnostics.bind(("127.0.0.1", port + 100))
            except OSError:
                continue
            print(home.getsockname()[1], port)
            break
PY
}

start_postgres() {
  local port
  E2E_PG_CONTAINER=$(docker --context "$E2E_DOCKER_CONTEXT" run -d --rm \
    --tmpfs /var/lib/postgresql/data:rw,size=768m -p 127.0.0.1::5432 \
    -e POSTGRES_PASSWORD=e2e-local-only -e POSTGRES_DB=paymux_test postgres:17) || return
  port=$(docker --context "$E2E_DOCKER_CONTEXT" port "$E2E_PG_CONTAINER" 5432/tcp) || return
  PAYMUX_TEST_POSTGRES_URL="postgres://postgres:e2e-local-only@${port}/paymux_test?sslmode=disable"
}
wait_postgres() {
  local i
  for i in $(seq 1 30); do
    if PGCONNECT_TIMEOUT=2 "$root/scripts/e2e-psql.sh" "$PAYMUX_TEST_POSTGRES_URL" -v ON_ERROR_STOP=1 -Atc \
      "SELECT 1 / (current_setting('server_version_num')::int / 10000 = 17)::int" >/dev/null 2>&1; then
      return 0
    fi
    sleep 1
  done
  echo "A ready PostgreSQL 17 test database is required" >&2
  return 1
}

export PAYMUX_SMOKE_PSQL="$root/scripts/e2e-psql.sh"
for repo in xpay thai; do
  cd "$root"
  if [[ $repo == thai ]]; then cd "$thai"; fi
  if run all browser-dependencies bun install --cwd frontend --frozen-lockfile &&
     run all chromium bash -c 'cd frontend && bun x playwright install chromium-headless-shell'; then
    read -r home_port dashboard_port <<< "$(browser_ports)"
    mkdir "$results/$repo-tmp"
    run sqlite public-web env HOME_TEST_PORT="$home_port" TMPDIR="$results/$repo-tmp" \
      PLAYWRIGHT_JSON_OUTPUT_FILE="$results/$repo-public.json" \
      bun run --cwd frontend test:home --reporter=line,json --output="$results/$repo-public-traces" || true
    run sqlite dashboard env PAYMUX_E2E_PORT="$dashboard_port" TMPDIR="$results/$repo-tmp" \
      PLAYWRIGHT_JSON_OUTPUT_FILE="$results/$repo-dashboard.json" \
      bun run --cwd frontend test:dashboard --reporter=line,json --output="$results/$repo-dashboard-traces" || true
  fi

  export PAYMUX_TEST_POSTGRES_URL=
  run sqlite simulator-smoke bash scripts/smoke.sh || true
  if [[ $repo == thai ]]; then
    run sqlite promptpay go test -count=1 ./pkg/hub -run '^TestPromptPayEndToEnd$/^sqlite$' || true
    PAYMUX_TEST_POSTGRES_URL=${THAI_TEST_DATABASE_URL:-}
  else
    PAYMUX_TEST_POSTGRES_URL=${XPAY_TEST_DATABASE_URL:-}
  fi
  if [[ -z $PAYMUX_TEST_POSTGRES_URL ]]; then
    # This function must run in the parent shell so its URL and container ID
    # remain available to the smoke tests and the cleanup trap.
    run postgres provision start_postgres || { cleanup; continue; }
  fi
  if run postgres ready wait_postgres; then
    run postgres simulator-smoke env PAYMUX_SMOKE_POSTGRES_ONLY=1 bash scripts/smoke.sh || true
    if [[ $repo == thai ]]; then
      run postgres promptpay env PAYMUX_REQUIRE_PG=1 go test -count=1 ./pkg/hub -run '^TestPromptPayEndToEnd$/^postgres$' || true
    fi
  fi
  cleanup
done
exit "$failed"
