#!/usr/bin/env bash
# Fixture test for lockfile/check.sh: a public-only lockfile (with a workspace link) passes; one
# planted internal, git, or file URL fails and the message names the host.
set -euo pipefail

here=$(cd "$(dirname "$0")" && pwd)
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

write_lock() {
  cat > "$1" <<'JSON'
{
  "name": "fixture",
  "lockfileVersion": 3,
  "packages": {
    "": { "name": "fixture" },
    "node_modules/a": { "version": "1.0.0", "resolved": "https://registry.npmjs.org/a/-/a-1.0.0.tgz" },
    "node_modules/member": { "resolved": "packages/member", "link": true },
    "node_modules/b": { "version": "2.0.0", "resolved": "RESOLVED_B" }
  }
}
JSON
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

lock="$work/package-lock.json"
for url in \
  "https://registry.npmjs.org/b/-/b-2.0.0.tgz|public" \
  "https://npm.internal.example/b/-/b-2.0.0.tgz|internal" \
  "git+ssh://git@example.invalid/b.git|git" \
  "file:../b|file"; do
  write_lock "$lock"
  resolved=${url%%|*}
  kind=${url##*|}
  jq --arg url "$resolved" '.packages["node_modules/b"].resolved = $url' "$lock" > "$lock.tmp"
  mv "$lock.tmp" "$lock"
  case "$kind" in
    public) expect_pass "$lock" "a public-only lockfile" ;;
    internal) expect_fail "$lock" "an internal registry URL" "npm.internal.example" ;;
    git) expect_fail "$lock" "a git URL" "git+ssh://git@example.invalid" ;;
    file) expect_fail "$lock" "a file URL" "file" ;;
  esac
done

if "$here/check.sh" >/dev/null 2>&1; then
  echo "FAIL: no arguments were accepted" >&2
  exit 1
fi
echo "lockfile check: all checks passed"
