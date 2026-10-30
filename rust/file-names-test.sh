#!/usr/bin/env bash
# Fixture test for rust/file-names-check.sh against a throwaway git repository: a snake_case
# tree passes; a kebab-case file fails and is named; a kebab directory does not; zero .rs
# files fails; a non-git path fails.
set -euo pipefail

here=$(cd "$(dirname "$0")" && pwd)
CHECK="$here/file-names-check.sh"
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

git -C "$work" init -q
git -C "$work" config user.email t@example.com
git -C "$work" config user.name t

out=$("$CHECK" "$work" 2>&1) && { echo "FAIL: zero .rs files accepted: $out" >&2; exit 1; }
printf '%s' "$out" | grep -qF 'examined zero' || { echo "FAIL: zero-input message: $out" >&2; exit 1; }
echo "ok: fails on zero .rs files"

mkdir -p "$work/src/crate-name"
printf 'pub fn ok() {}\n' > "$work/src/lib.rs"
printf 'pub fn nested() {}\n' > "$work/src/crate-name/mod_entry.rs"
git -C "$work" add .
"$CHECK" "$work" >/dev/null || { echo "FAIL: snake_case files inside a kebab crate dir should pass" >&2; exit 1; }
echo "ok: snake_case files pass, kebab directory names are not file names"

printf 'pub fn bad() {}\n' > "$work/src/foo-bar.rs"
git -C "$work" add .
out=$("$CHECK" "$work" 2>&1) && { echo "FAIL: a kebab-case file was accepted" >&2; exit 1; }
printf '%s' "$out" | grep -qF 'src/foo-bar.rs' || { echo "FAIL: finding names the path: $out" >&2; exit 1; }
printf '%s' "$out" | grep -qF 'snake_case' || { echo "FAIL: finding gives the fix: $out" >&2; exit 1; }
echo "ok: a kebab-case .rs file fails and is named"

rm "$work/src/foo-bar.rs"
git -C "$work" add -A
"$CHECK" "$work" >/dev/null || { echo "FAIL: tree passes again after removing the kebab file" >&2; exit 1; }
echo "ok: tree passes after the kebab file is removed"

nongit=$(mktemp -d)
trap 'rm -rf "$work" "$nongit"' EXIT
if "$CHECK" "$nongit" >/dev/null 2>&1; then echo "FAIL: non-git path accepted" >&2; exit 1; fi
echo "ok: a non-git path is refused"

echo "file-names-test: all checks passed"
