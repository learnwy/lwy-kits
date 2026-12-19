#!/usr/bin/env bash
# Fixture test for lockfile/check.sh: a public-only pnpm lockfile (with a workspace link and a
# public tarball) passes; one planted internal tarball, git, or directory resolution fails and
# the message names its source.
set -euo pipefail

here=$(cd "$(dirname "$0")" && pwd)
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

# $1: the lockfile to write; $2: package b's resolution map.
write_lock() {
  cat > "$1" <<YAML
lockfileVersion: '9.0'

importers:

  .:
    dependencies:
      a:
        specifier: 1.0.0
        version: 1.0.0
      b:
        specifier: 2.0.0
        version: 2.0.0
      member:
        specifier: link:packages/member
        version: link:packages/member

packages:

  a@1.0.0:
    resolution: {integrity: sha512-AAAA}

  b@2.0.0:
    resolution: $2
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

lock="$work/pnpm-lock.yaml"
write_lock "$lock" '{integrity: sha512-BBBB}'
expect_pass "$lock" "a registry package (integrity only)"
write_lock "$lock" '{integrity: sha512-BBBB, tarball: https://registry.npmjs.org/b/-/b-2.0.0.tgz}'
expect_pass "$lock" "a public tarball"
write_lock "$lock" '{integrity: sha512-BBBB, tarball: https://npm.internal.example/b/-/b-2.0.0.tgz}'
expect_fail "$lock" "an internal registry tarball" "npm.internal.example"
write_lock "$lock" '{commit: 0123abc, repo: git+ssh://git@example.invalid/b.git, type: git}'
expect_fail "$lock" "a git resolution" "git+ssh://git@example.invalid"
write_lock "$lock" '{directory: ../b, type: directory}'
expect_fail "$lock" "a directory resolution" "../b"

expect_fail "$work/missing.yaml" "a missing lockfile" "examined zero packages"
: >"$lock"
expect_fail "$lock" "an empty lockfile" "examined zero packages"

if "$here/check.sh" >/dev/null 2>&1; then
  echo "FAIL: no arguments were accepted" >&2
  exit 1
fi
echo "lockfile check: all checks passed"
