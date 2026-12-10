#!/usr/bin/env bash
# Manage sibling git worktrees for parallel xPay development (SSH-friendly).
#
# Layout (next to the main checkout):
#   <parent>/xPay              main
#   <parent>/xPay-frontend     wt/frontend
#   <parent>/xPay-backend      wt/backend
#   <parent>/xPay-connectors   wt/connectors
#   <parent>/xPay-modules      wt/modules
#   <parent>/xPay-payment-tester  feat/payment-test-app (optional)
#
# Usage:
#   ./scripts/worktrees.sh setup
#   ./scripts/worktrees.sh list
#   ./scripts/worktrees.sh paths
#   ./scripts/worktrees.sh remove frontend
#   ./scripts/worktrees.sh ssh-hint
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
PARENT="$(cd "$ROOT/.." && pwd)"
BASE_BRANCH="${XPAY_WORKTREE_BASE:-main}"

# name|branch|dir-suffix|focus hint
SLOTS=(
  "frontend|wt/frontend|xPay-frontend|frontend/ (dashboard + home)"
  "backend|wt/backend|xPay-backend|cmd/ + internal/ + pkg/"
  "connectors|wt/connectors|xPay-connectors|connectors/ (provider modules)"
  "modules|wt/modules|xPay-modules|internal/ modules + sdk/"
  "payment-tester|feat/payment-test-app|xPay-payment-tester|examples/payment-tester/"
)

die() { echo "error: $*" >&2; exit 1; }

need_git() {
  git -C "$ROOT" rev-parse --is-inside-work-tree >/dev/null 2>&1 || die "not a git repo: $ROOT"
}

slot_field() {
  local row="$1" idx="$2"
  IFS='|' read -r -a parts <<<"$row"
  printf '%s' "${parts[$idx]}"
}

find_slot() {
  local want="$1" row
  for row in "${SLOTS[@]}"; do
    if [[ "$(slot_field "$row" 0)" == "$want" ]]; then
      printf '%s' "$row"
      return 0
    fi
  done
  return 1
}

ensure_branch() {
  local branch="$1"
  if git -C "$ROOT" show-ref --verify --quiet "refs/heads/$branch"; then
    return 0
  fi
  git -C "$ROOT" branch "$branch" "$BASE_BRANCH"
  echo "created branch $branch from $BASE_BRANCH"
}

add_one() {
  local name="$1" branch="$2" dir="$3" focus="$4"
  local path="$PARENT/$dir"
  write_slot() {
    mkdir -p "$path/.xpay"
    cat >"$path/.xpay/slot" <<EOF
name=$name
branch=$branch
focus=$focus
main=$ROOT
EOF
  }
  if [[ -e "$path" ]]; then
    if git -C "$ROOT" worktree list --porcelain | grep -q "^worktree $path\$"; then
      write_slot
      echo "ok  $name  already attached  $path  ($focus)"
      return 0
    fi
    die "$path exists but is not this repo's worktree"
  fi
  ensure_branch "$branch"
  git -C "$ROOT" worktree add "$path" "$branch"
  write_slot
  echo "add $name  $path  [$branch]  focus: $focus"
}

cmd_setup() {
  need_git
  git -C "$ROOT" rev-parse --verify "$BASE_BRANCH" >/dev/null || die "base branch missing: $BASE_BRANCH"
  local row name branch dir focus
  for row in "${SLOTS[@]}"; do
    name="$(slot_field "$row" 0)"
    branch="$(slot_field "$row" 1)"
    dir="$(slot_field "$row" 2)"
    focus="$(slot_field "$row" 3)"
    add_one "$name" "$branch" "$dir" "$focus"
  done
  echo
  cmd_paths
}

cmd_list() {
  need_git
  git -C "$ROOT" worktree list
}

cmd_paths() {
  local row name dir path
  echo "SSH / Cursor paths (sibling checkouts):"
  printf '  %-16s %s\n' "main" "$ROOT"
  for row in "${SLOTS[@]}"; do
    name="$(slot_field "$row" 0)"
    dir="$(slot_field "$row" 2)"
    path="$PARENT/$dir"
    if [[ -d "$path" ]]; then
      printf '  %-16s %s\n' "$name" "$path"
    else
      printf '  %-16s %s  (missing — run setup)\n' "$name" "$path"
    fi
  done
}

cmd_remove() {
  need_git
  local name="${1:-}"
  [[ -n "$name" ]] || die "usage: $0 remove <slot>"
  local row path branch
  row="$(find_slot "$name")" || die "unknown slot: $name (frontend|backend|connectors|modules|payment-tester)"
  branch="$(slot_field "$row" 1)"
  path="$PARENT/$(slot_field "$row" 2)"
  [[ -d "$path" ]] || die "worktree path missing: $path"
  git -C "$ROOT" worktree remove --force "$path"
  echo "removed $name ($path)"
  echo "branch $branch kept; delete with: git branch -D $branch"
}

cmd_ssh_hint() {
  cmd_paths
  cat <<EOF

Remote SSH tips:
  1. Open the multi-root workspace: $ROOT/xpay.dev.code-workspace
     (or open one sibling folder per Cursor window)
  2. Each slot has its own branch — commit there, then merge/PR into main
  3. Shared data/secrets stay on main checkout:
       hub data:  $ROOT/data
       env:       $ROOT/.env
  4. Typical split:
       frontend window  → cd $PARENT/xPay-frontend && (cd frontend && bun dev)
       backend window   → cd $PARENT/xPay-backend && make build && ./bin/paymux
       connectors       → edit under $PARENT/xPay-connectors/connectors
       modules          → edit internal/ + sdk/ under $PARENT/xPay-modules
  5. Re-link after clone on a new machine:
       git clone git@github.com:xpopit/xpay.git xPay && cd xPay && ./scripts/worktrees.sh setup
EOF
}

usage() {
  cat <<EOF
usage: $0 <command>

commands:
  setup       create all sibling worktrees (idempotent)
  list        git worktree list
  paths       print absolute paths for SSH / editors
  remove NAME remove one slot worktree (keeps branch)
  ssh-hint    paths + how to develop over SSH
EOF
}

main() {
  local cmd="${1:-}"
  shift || true
  case "$cmd" in
    setup) cmd_setup "$@" ;;
    list) cmd_list "$@" ;;
    paths) cmd_paths "$@" ;;
    remove) cmd_remove "$@" ;;
    ssh-hint) cmd_ssh_hint "$@" ;;
    -h|--help|help|"") usage ;;
    *) die "unknown command: $cmd" ;;
  esac
}

main "$@"
