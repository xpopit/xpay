#!/usr/bin/env bash
# Run smoke's schema setup and cleanup even on hosts without a psql client.
set -euo pipefail
dsn=$1
shift
if [[ -n ${E2E_PG_CONTAINER:-} ]]; then
  exec docker --context "$E2E_DOCKER_CONTEXT" exec "$E2E_PG_CONTAINER" psql -U postgres -d paymux_test "$@"
fi
if command -v psql >/dev/null; then
  PGSERVICEFILE=/dev/null exec psql "$dsn" "$@"
fi
E2E_PSQL_DSN="$dsn" exec docker --context "$E2E_DOCKER_CONTEXT" run --rm -e E2E_PSQL_DSN -e PGCONNECT_TIMEOUT \
  --entrypoint sh postgres:17 -c 'exec psql "$E2E_PSQL_DSN" "$@"' psql "$@"
