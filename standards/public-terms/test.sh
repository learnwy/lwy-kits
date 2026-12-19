#!/usr/bin/env bash
# Fixture tests for public-terms/check.sh: a clean fixture passes, a planted synthetic private
# term is rejected with file:line, and LICENSE/lockfiles/binary/fixtures-rejected are skipped.
# Also covers directory mode outside git, pattern precedence, the synthetic default, the inline
# allow marker, and usage errors. All fixtures live in one mktemp directory removed on exit.
set -euo pipefail

here=$(cd "$(dirname "$0")" && pwd)
checker="$here/check.sh"
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT

make_repo() {
  mkdir -p "$1"
  git -C "$1" init -q
  git -C "$1" config user.email test@example.com
  git -C "$1" config user.name test
}

# 1. A clean text fixture passes with a caller-supplied regex.
make_repo "$tmp/clean"
mkdir -p "$tmp/clean/src"
printf 'export const label = "public example";\n' > "$tmp/clean/src/a.ts"
(cd "$tmp/clean" && LWY_PRIVATE_TERMS_REGEX='INTERNAL_CORP_TOKEN' "$checker") >/dev/null # public-terms:allow
echo "ok: clean fixture passes"

# 2. A forbidden term is rejected and the diagnostic names file and line.
make_repo "$tmp/bad"
mkdir -p "$tmp/bad/src"
printf 'first line\nsecond INTERNAL_CORP_TOKEN line\n' > "$tmp/bad/src/bad.txt" # public-terms:allow
if out=$(cd "$tmp/bad" && LWY_PRIVATE_TERMS_REGEX='INTERNAL_CORP_TOKEN' "$checker" 2>&1); then # public-terms:allow
  echo "FAIL: accepted a forbidden term" >&2
  exit 1
fi
printf '%s\n' "$out" | grep -qF "src/bad.txt:2:" || { echo "FAIL: expected src/bad.txt:2: $out" >&2; exit 1; }
echo "ok: forbidden term rejected with file:line"

# 3. LICENSE, lockfiles, binary files, and fixtures/rejected are skipped.
make_repo "$tmp/excl"
mkdir -p "$tmp/excl/src" "$tmp/excl/fixtures/rejected"
printf 'INTERNAL_CORP_TOKEN\n' > "$tmp/excl/LICENSE" # public-terms:allow
printf 'INTERNAL_CORP_TOKEN\n' > "$tmp/excl/pnpm-lock.yaml" # public-terms:allow
printf 'INTERNAL_CORP_TOKEN\n' > "$tmp/excl/fixtures/rejected/evil.txt" # public-terms:allow
printf 'binary\000INTERNAL_CORP_TOKEN\n' > "$tmp/excl/blob.bin" # public-terms:allow
printf 'export const ok = 1;\n' > "$tmp/excl/src/ok.ts"
(cd "$tmp/excl" && LWY_PRIVATE_TERMS_REGEX='INTERNAL_CORP_TOKEN' "$checker") >/dev/null # public-terms:allow
echo "ok: LICENSE, lockfiles, binaries, and fixtures/rejected are excluded"

# The same term in a normal source file is still caught and excluded paths are never named.
printf 'INTERNAL_CORP_TOKEN\n' > "$tmp/excl/src/hit.ts" # public-terms:allow
if out=$(cd "$tmp/excl" && LWY_PRIVATE_TERMS_REGEX='INTERNAL_CORP_TOKEN' "$checker" 2>&1); then # public-terms:allow
  echo "FAIL: a source hit was accepted alongside exclusions" >&2
  exit 1
fi
printf '%s\n' "$out" | grep -qF "src/hit.ts:1:" || { echo "FAIL: source hit not named: $out" >&2; exit 1; }
if printf '%s\n' "$out" | grep -qE 'LICENSE|pnpm-lock|rejected|blob\.bin'; then
  echo "FAIL: an excluded file was reported: $out" >&2
  exit 1
fi
echo "ok: exclusions hold while a normal source hit is reported"

# 4. An explicit directory is scanned even outside a git tree, with file:line.
mkdir -p "$tmp/plain/sub"
printf 'clean public text\n' > "$tmp/plain/a.txt"
printf 'one\nsee https://acme-internal.example/x now\n' > "$tmp/plain/sub/b.txt" # public-terms:allow
if out=$(LWY_PRIVATE_TERMS_REGEX='acme-internal\.example' "$checker" "$tmp/plain" 2>&1); then # public-terms:allow
  echo "FAIL: directory scan accepted a term" >&2
  exit 1
fi
printf '%s\n' "$out" | grep -qF "sub/b.txt:2:" || { echo "FAIL: directory file:line missing: $out" >&2; exit 1; }
echo "ok: an explicit directory is scanned with file:line"

# 5. --pattern-file wins over LWY_PRIVATE_TERMS_REGEX; comments/blanks in the file are ignored.
make_repo "$tmp/prec"
printf 'ENV_TOKEN\n' > "$tmp/prec/a.txt"
printf 'FILE_TOKEN\n' > "$tmp/prec/b.txt"
printf '# a comment\n\nFILE_TOKEN\n' > "$tmp/pats.txt"
if out=$(cd "$tmp/prec" && LWY_PRIVATE_TERMS_REGEX='ENV_TOKEN' "$checker" --pattern-file "$tmp/pats.txt" 2>&1); then
  echo "FAIL: --pattern-file did not take precedence" >&2
  exit 1
fi
printf '%s\n' "$out" | grep -qF "b.txt:" || { echo "FAIL: pattern-file hit missing: $out" >&2; exit 1; }
if printf '%s\n' "$out" | grep -qF "a.txt:"; then
  echo "FAIL: env regex leaked while --pattern-file was active: $out" >&2
  exit 1
fi
echo "ok: --pattern-file precedes the env regex and skips comments"

# 6. LWY_PRIVATE_TERMS_REGEX replaces (does not merge with) the shipped default.
make_repo "$tmp/env"
printf 'ENV_ONLY_TOKEN\n' > "$tmp/env/e_env.txt"
printf 'INTERNAL_CORP_TOKEN\n' > "$tmp/env/e_def.txt" # public-terms:allow
if out=$(cd "$tmp/env" && LWY_PRIVATE_TERMS_REGEX='ENV_ONLY_TOKEN' "$checker" 2>&1); then
  echo "FAIL: env regex did not reject its term" >&2
  exit 1
fi
printf '%s\n' "$out" | grep -qF "e_env.txt:" || { echo "FAIL: env hit missing: $out" >&2; exit 1; }
if printf '%s\n' "$out" | grep -qF "e_def.txt:"; then
  echo "FAIL: the default pattern merged with the env regex: $out" >&2
  exit 1
fi
echo "ok: the env regex replaces the default pattern"

# 7. With no caller pattern, the synthetic shipped default rejects its placeholder token.
make_repo "$tmp/def"
printf 'before INTERNAL_CORP_TOKEN after\n' > "$tmp/def/d.txt" # public-terms:allow
if out=$(cd "$tmp/def" && "$checker" 2>&1); then
  echo "FAIL: the synthetic default accepted its placeholder" >&2
  exit 1
fi
printf '%s\n' "$out" | grep -qF "d.txt:1:" || { echo "FAIL: default hit missing: $out" >&2; exit 1; }
echo "ok: the shipped synthetic default rejects its placeholder"

# 8. An inline allow marker suppresses an intentional synthetic fixture line.
make_repo "$tmp/allow"
printf 'INTERNAL_CORP_TOKEN // public-terms:allow\n' > "$tmp/allow/a.txt" # public-terms:allow
(cd "$tmp/allow" && LWY_PRIVATE_TERMS_REGEX='INTERNAL_CORP_TOKEN' "$checker") >/dev/null # public-terms:allow
echo "ok: an inline public-terms:allow marker suppresses the line"

# 9. Usage and pattern errors exit non-zero (distinct from a clean scan).
if "$checker" --pattern-file "$tmp/does-not-exist" >/dev/null 2>&1; then
  echo "FAIL: a missing pattern file was accepted" >&2
  exit 1
fi
if LWY_PRIVATE_TERMS_REGEX='[' "$checker" >/dev/null 2>&1; then
  echo "FAIL: an invalid regex was accepted" >&2
  exit 1
fi
echo "ok: missing pattern file and invalid regex fail"

echo "public-terms/test.sh: all fixture cases passed"
