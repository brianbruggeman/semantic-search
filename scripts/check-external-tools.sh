#!/usr/bin/env bash
# Every external binary this tree shells out to must be resolvable on the host that runs it.
# A test that spawns an undeclared tool passes on the author's machine and fails on the next
# one with "No such file or directory"; this turns that silent environment dependency into a
# gate failure that names the tool and its first use.
#
# src/ and tests/ are strict (the gate runs them). examples/ is advisory: an example may
# require a tool the gate never invokes, but the requirement is still printed.
#
# usage: check-external-tools.sh [root]
set -uo pipefail

root="${1:-$(cd "$(dirname "$0")/.." && pwd)}"
cd "$root" || { echo "FAIL: no such root $root"; exit 2; }

if git rev-parse --is-inside-work-tree >/dev/null 2>&1; then
  files=$(git ls-files '*.rs' | grep -v '^vendor/')
else
  files=$(find . -name '*.rs' -not -path './target/*' -not -path './vendor/*' | sed 's|^\./||')
fi

# Command::new("name") with a bare name is a PATH lookup; a path or a variable is not.
uses=$(printf '%s\n' $files | xargs grep -HoE 'Command::new\("[^"/]+"\)' 2>/dev/null \
  | sed -E 's/^(.*):Command::new\("([^"]+)"\)$/\2 \1/' | sort -u)

missing=0
while read -r name where; do
  [ -n "${name:-}" ] || continue
  command -v "$name" >/dev/null 2>&1 && continue
  case "$where" in
    examples/*|*/examples/*)
      echo "note: example needs external tool: $name (first use $where)"
      ;;
    *)
      echo "missing external tool: $name (first use $where)"
      missing=$((missing + 1))
      ;;
  esac
done <<< "$uses"

if [ "$missing" -ne 0 ]; then
  echo "FAIL: $missing external tool(s) used under src/ or tests/ are not installed"
  exit 1
fi
echo "ok: every external tool under src/ and tests/ resolves ($(printf '%s\n' "$uses" | grep -c . ) call site(s))"
