#!/usr/bin/env bash
# Fixture test for versions/check.sh against a throwaway catalog: a workspace catalog and a
# manifest that agree pass (link, workspace, and catalog values included); a different version
# or an entry the catalog lacks fails and the message names the dependency.
set -euo pipefail

here=$(cd "$(dirname "$0")" && pwd)
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

export LWY_VERSION_CATALOG="$work/catalog.yaml"
cat >"$LWY_VERSION_CATALOG" <<'YAML'
# shared
catalog:
  '@scope/a': 1.0.0
  b: 2.0.0 # trailing comment
YAML

# $1: the pnpm-workspace.yaml to write; $2: b's pin.
write_workspace() {
  cat >"$1" <<YAML
packages:
  - packages/*

catalog:
  # a comment line
  '@scope/a': 1.0.0
  '@learnwy/ui': link:../../libs/web/packages/ui
  b: $2

allowBuilds:
  c: false
YAML
}

expect_pass() {
  "$here/check.sh" "$1" >/dev/null 2>&1 || { echo "FAIL: $2 was refused" >&2; exit 1; }
  echo "ok: $2"
}

expect_fail() {
  local out
  if out=$("$here/check.sh" "$1" 2>&1); then
    echo "FAIL: $2 was accepted" >&2
    exit 1
  fi
  printf '%s' "$out" | grep -q "$3" || { echo "FAIL: $2 did not name $3: $out" >&2; exit 1; }
  echo "ok: $2"
}

workspace="$work/pnpm-workspace.yaml"
write_workspace "$workspace" 2.0.0
expect_pass "$workspace" "a workspace catalog equal to the shared one"
write_workspace "$workspace" 2.0.1
expect_fail "$workspace" "a workspace catalog with a different version" "b is 2.0.1"
write_workspace "$workspace" "2.0.0
  d: 4.0.0"
expect_fail "$workspace" "a workspace catalog entry the shared one lacks" "d 4.0.0 is not in"

manifest="$work/package.json"
printf '%s\n' '{"devDependencies": {"@scope/a": "1.0.0", "b": "catalog:", "e": "workspace:*"}}' >"$manifest"
expect_pass "$manifest" "a manifest equal to the shared catalog"
printf '%s\n' '{"dependencies": {"@scope/a": "1.1.0"}}' >"$manifest"
expect_fail "$manifest" "a manifest with a different version" "@scope/a is 1.1.0"
printf '%s\n' '{"name": "no-pins"}' >"$manifest"
expect_fail "$manifest" "a manifest with zero pins" "examined zero dependency pins"
printf 'packages:\n  - packages/*\n' >"$workspace"
expect_fail "$workspace" "a workspace file without a catalog block" "examined zero dependency pins"
expect_fail "$work/missing.yaml" "a missing file" "no such file"

if "$here/check.sh" >/dev/null 2>&1; then
  echo "FAIL: no arguments were accepted" >&2
  exit 1
fi
echo "versions check: all checks passed"
