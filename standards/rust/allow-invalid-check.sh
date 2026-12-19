#!/usr/bin/env bash
# allow-invalid check: every `allow-invalid = true` entry of a Clippy configuration resolves.
#
# Clippy silently ignores a `disallowed-*` path it cannot resolve when the entry says
# `allow-invalid = true` (needed for crates a repository may not depend on). A typo in such a
# path, or a rename in the banned crate, would therefore make the ban inert everywhere without a
# sound. This runs Clippy with the given configuration over
# `fixtures/rejected/rust-allow-invalid`, which calls each banned path once, and fails unless
# every allow-invalid path is reported. A new allow-invalid entry needs a call there too.
#
#   rust/allow-invalid-check.sh [clippy.toml]   (default: rust/clippy.toml)
set -euo pipefail

here=$(cd "$(dirname "$0")" && pwd)
conf=${1:-$here/clippy.toml}
fixture="$here/../fixtures/rejected/rust-allow-invalid"

if [ ! -f "$conf" ]; then
  echo "allow-invalid check: $conf: no such file" >&2
  exit 2
fi
paths=$(grep -E 'allow-invalid[[:space:]]*=[[:space:]]*true' "$conf" |
  sed -E 's/.*path[[:space:]]*=[[:space:]]*"([^"]+)".*/\1/' || true)
if [ -z "$paths" ]; then
  echo "allow-invalid check: $conf: examined zero allow-invalid entries" >&2
  exit 1
fi

confdir=$(mktemp -d)
trap 'rm -rf "$confdir"' EXIT
cp "$conf" "$confdir/clippy.toml"

# Clean the fixture's own crates so Clippy re-reads the configuration; registry crates stay built.
(cd "$fixture" && cargo clean --quiet -p rejected-allow-invalid -p lwy-time -p lwy-diag)
if ! out=$(cd "$fixture" && CLIPPY_CONF_DIR="$confdir" cargo clippy --quiet --message-format=short 2>&1); then
  echo "allow-invalid check: the fixture did not build:" >&2
  printf '%s\n' "$out" >&2
  exit 1
fi

status=0
checked=0
while IFS= read -r path; do
  checked=$((checked + 1))
  if ! printf '%s\n' "$out" | grep -qE "use of a disallowed [a-z]+ \`${path//./\\.}\`"; then
    echo "allow-invalid check: \`$path\` is never reported; it resolves to nothing (a typo, or the" >&2
    echo "  crate renamed it), or fixtures/rejected/rust-allow-invalid lacks a call through it" >&2
    status=1
  fi
done <<<"$paths"
if [ "$status" -eq 0 ]; then
  echo "allow-invalid check: $checked allow-invalid paths resolve and fire"
fi
exit "$status"
