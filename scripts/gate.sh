#!/usr/bin/env bash
# The tree's gate. Workers run this before a commit; .githooks/pre-push runs --fast.
#   scripts/gate.sh          clippy, external tools, full test suite
#   scripts/gate.sh --fast   clippy and external tools only (push-sized)
set -uo pipefail

root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root" || exit 2
log="$(mktemp -t ss-gate)"
status=0

step() {
  name=$1; shift
  if "$@" >"$log" 2>&1; then
    echo "ok   $name"
  else
    echo "FAIL $name"
    # the failing test name first, so a red gate names itself; the tail is only context
    grep -E "^test .* FAILED|panicked at|assertion|^error(\[|:)" "$log" | head -15
    echo "---"
    tail -20 "$log"
    status=1
  fi
}

step "clippy" cargo clippy --workspace --all-targets --message-format=short
step "external tools" scripts/check-external-tools.sh "$root"
if [ "${1:-}" != "--fast" ]; then
  step "tests" cargo test --workspace --no-fail-fast
fi

rm -f "$log"
[ "$status" -eq 0 ] && echo "gate ok" || echo "gate FAILED"
exit "$status"
