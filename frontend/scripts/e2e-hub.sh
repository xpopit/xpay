#!/usr/bin/env bash
# Start the xpay hub (dashboard embedded) as the e2e app under test.
#
# Same recipe as dashboard/e2e/global-setup.ts (hub-env.ts), but persistent:
# binary + dashboard build are cached, data dir survives across runs, and the
# master key is stored so SQLite data stays readable. Port 8094 by default —
# 8093 is Playwright's, 18080 is taken by another service on this machine.
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
FRONTEND="$(cd "$SCRIPT_DIR/.." && pwd)"
ROOT="$(cd "$FRONTEND/.." && pwd)"

PORT="${XPAY_E2E_HUB_PORT:-8094}"
DATA="$FRONTEND/.e2e/hub-data"
BIN="$FRONTEND/.e2e/hub-bin/xpay"

# Drop any inherited XPAY_* so the hub can only ever touch $DATA.
while IFS='=' read -r name _; do
  case "$name" in XPAY_*) unset "$name" ;; esac
done < <(env)

export XPAY_ENV_FILE="$DATA/no-such.env" # deliberately nonexistent → empty config
export XPAY_ENV=development
# UAT overrides: real users reach the hub over the LAN (e.g. UAT_LISTEN=10.252.1.8:8094).
# Default stays loopback so ordinary e2e runs never expose the dev hub.
export XPAY_BASE_URL="${UAT_BASE_URL:-http://127.0.0.1:$PORT}"
export XPAY_LISTEN="${UAT_LISTEN:-127.0.0.1:$PORT}"
export XPAY_INTERNAL_LISTEN="127.0.0.1:$((PORT + 100))"
export XPAY_DATA_DIR="$DATA"
export XPAY_DEV_SKIP_2FA=true
export XPAY_TZ=Asia/Kolkata

BUN="$(command -v bun || echo /Users/xpop/.bun/bin/bun)"

# Build (cached). FORCE_HUB_BUILD=1 rebuilds after source changes.
if [ ! -x "$BIN" ] || [ "${FORCE_HUB_BUILD:-}" = "1" ]; then
  mkdir -p "$(dirname "$BIN")"
  (cd "$ROOT" && CGO_ENABLED=0 go build -o "$BIN" ./cmd/xpay)
  (cd "$FRONTEND" && "$BUN" run build:dashboard)
fi

# One-time seed; the master key must stay stable or the DB becomes unreadable.
if [ ! -f "$DATA/xpay.db" ]; then
  mkdir -p "$DATA"
  if [ ! -f "$DATA/master.key" ]; then
    (umask 077; openssl rand -base64 32 > "$DATA/master.key")
  fi
  export XPAY_MASTER_KEY="$(cat "$DATA/master.key")"
  "$BIN" migrate
  printf 'correct horse battery\n' | "$BIN" user create --email owner@example.com --role admin --password-stdin
  "$BIN" app create --name Demo --slug demo
  "$BIN" fx set --currency USD --date "$(date +%F)" --rate 83.2500
else
  export XPAY_MASTER_KEY="$(cat "$DATA/master.key")"
fi

exec "$BIN" serve
