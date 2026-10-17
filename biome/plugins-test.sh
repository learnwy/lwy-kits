#!/usr/bin/env bash
# Fixture test for biome/plugins-check.mjs: a root enabling every required plugin (and a nested
# configuration with a resolving path) passes, and so does the owner an `exempt` line names; a
# root missing one, an exemption without a reason or for an unrequired plugin, a nested path that
# names no file, only nested configurations, and no arguments each fail.
set -euo pipefail

here=$(cd "$(dirname "$0")" && pwd)
fixtures="$here/../fixtures"
check() { node "$here/plugins-check.mjs" "$@"; }

check "$fixtures/biome-parity/biome.jsonc" "$fixtures/biome-parity/app/biome.jsonc" >/dev/null ||
  { echo "FAIL: the control root was refused" >&2; exit 1; }
echo "ok: a root with every required plugin passes"

# $1: what; $2: the text the message must contain; the rest: the arguments.
expect_fail() {
  local what=$1 text=$2 out
  shift 2
  if out=$(check "$@" 2>&1); then
    echo "FAIL: $what was accepted" >&2
    exit 1
  fi
  printf '%s' "$out" | grep -qF "$text" || { echo "FAIL: $what did not report '$text': $out" >&2; exit 1; }
  echo "ok: $what"
}

check "$fixtures/biome-parity-owner/biome.jsonc" >/dev/null ||
  { echo "FAIL: the exempted owner was refused" >&2; exit 1; }
echo "ok: the owner a list exemption names may leave that plugin off"

expect_fail "a root missing a required plugin" "no-raw-controls.grit is not enabled" \
  "$fixtures/rejected/biome-parity/missing/biome.jsonc"
expect_fail "an exemption without a reason" "needs exempt <plugin> <package> <reason>" \
  --list "$fixtures/rejected/biome-parity/bad-exempt.txt" "$fixtures/biome-parity/biome.jsonc"
expect_fail "an exemption for a plugin that is not required" "exempts a plugin the list does not require" \
  --list "$fixtures/rejected/biome-parity/bad-exempt.txt" "$fixtures/biome-parity/biome.jsonc"
expect_fail "a nested plugin path that names no file" "names no file, so the rule is inert" \
  "$fixtures/biome-parity/biome.jsonc" "$fixtures/rejected/biome-parity/inert/biome.jsonc"
expect_fail "only nested configurations" "examined zero root configurations" \
  "$fixtures/biome-parity/app/biome.jsonc"
if check >/dev/null 2>&1; then
  echo "FAIL: no arguments were accepted" >&2
  exit 1
fi
echo "biome plugin parity: all checks passed"
