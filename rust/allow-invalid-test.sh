#!/usr/bin/env bash
# Fixture test for rust/allow-invalid-check.sh: the shipped configuration passes; a copy with one
# allow-invalid path misspelled fails and names it; a configuration without allow-invalid entries
# fails as having examined nothing.
set -euo pipefail

here=$(cd "$(dirname "$0")" && pwd)
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

"$here/allow-invalid-check.sh" "$here/clippy.toml" >/dev/null ||
  { echo "FAIL: the shipped clippy.toml was refused" >&2; exit 1; }
echo "ok: every shipped allow-invalid path fires"

typo='tokio::process::Command::outptu'
sed 's/tokio::process::Command::output/tokio::process::Command::outptu/' "$here/clippy.toml" >"$work/clippy.toml"
grep -qF "$typo" "$work/clippy.toml" || { echo "FAIL: the typo fixture was not built" >&2; exit 1; }
if out=$("$here/allow-invalid-check.sh" "$work/clippy.toml" 2>&1); then
  echo "FAIL: a misspelled allow-invalid path was accepted" >&2
  exit 1
fi
printf '%s' "$out" | grep -qF "\`$typo\` is never reported" ||
  { echo "FAIL: the misspelled path was not named: $out" >&2; exit 1; }
echo "ok: a misspelled allow-invalid path fails"

grep -v 'allow-invalid' "$here/clippy.toml" >"$work/clippy.toml"
if out=$("$here/allow-invalid-check.sh" "$work/clippy.toml" 2>&1); then
  echo "FAIL: a configuration without allow-invalid entries was accepted" >&2
  exit 1
fi
printf '%s' "$out" | grep -qF "examined zero" ||
  { echo "FAIL: zero entries did not say so: $out" >&2; exit 1; }
echo "allow-invalid check: all checks passed"
