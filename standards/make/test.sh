#!/usr/bin/env bash
# Fixture test for make/loop-check.sh: the control Makefile (guarded loops, `for` in prose and
# variables) passes; the rejected one fails and names each unguarded loop's line; no arguments
# and a missing file fail.
set -euo pipefail

here=$(cd "$(dirname "$0")" && pwd)
fixtures="$here/../fixtures"

"$here/loop-check.sh" "$fixtures/make/Makefile" >/dev/null ||
  { echo "FAIL: the control Makefile was refused" >&2; exit 1; }
echo "ok: guarded loops and prose pass"

rejected="$fixtures/rejected/make-loop/Makefile"
if out=$("$here/loop-check.sh" "$rejected" 2>&1); then
  echo "FAIL: unguarded loops were accepted" >&2
  exit 1
fi
for line in 8 11 17; do
  printf '%s' "$out" | grep -qF "$rejected:$line:" ||
    { echo "FAIL: the loop on line $line was not named: $out" >&2; exit 1; }
done
echo "ok: every unguarded loop is named"

if "$here/loop-check.sh" >/dev/null 2>&1; then
  echo "FAIL: no arguments were accepted" >&2
  exit 1
fi
if "$here/loop-check.sh" "$fixtures/no-such/Makefile" >/dev/null 2>&1; then
  echo "FAIL: a missing Makefile was accepted" >&2
  exit 1
fi
echo "make loop check: all checks passed"
