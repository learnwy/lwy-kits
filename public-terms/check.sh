#!/usr/bin/env bash
# public-terms: an opt-in gate keeping private organization terms out of a public repository.
# The shipped default pattern file has only synthetic placeholders; adopters supply the real
# denylist privately via --pattern-file, LWY_PRIVATE_TERMS_PATTERN_FILE, or
# LWY_PRIVATE_TERMS_REGEX. Real terms are never written here, because publishing them would
# disclose them.
#
# Precedence: --pattern-file > LWY_PRIVATE_TERMS_PATTERN_FILE > LWY_PRIVATE_TERMS_REGEX >
# patterns.default.txt. Pattern files hold one ERE per line; # comments and blanks are ignored.
# Default scan is git tracked plus untracked-not-ignored files (as in portable-paths). Explicit
# path arguments are scanned as given (files or directories, also outside a git tree). Skips
# LICENSE, lockfiles, binary files, the active pattern file itself, and fixtures/rejected/. A
# matched line tagged `public-terms:allow` is suppressed. Hits print path:line:content to stderr
# and exit 1; usage/pattern errors exit 2; a clean run exits 0.
#
#   public-terms/check.sh [--pattern-file FILE] [path...]
set -euo pipefail

here=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
def_pat="$here/patterns.default.txt"
pat_file=""
regex=""
paths=()
while [ "$#" -gt 0 ]; do
  case "$1" in
    --pattern-file)
      if [ "$#" -lt 2 ]; then echo "public-terms: --pattern-file needs a path" >&2; exit 2; fi
      pat_file="$2"; shift 2 ;;
    --pattern-file=*) pat_file="${1#--pattern-file=}"; shift ;;
    -h|--help) grep '^#' "$0" | sed 's/^# \{0,1\}//'; exit 0 ;;
    --) shift; paths+=("$@"); break ;;
    -*) echo "public-terms: unknown option: $1" >&2; exit 2 ;;
    *) paths+=("$1"); shift ;;
  esac
done

src=""
if [ -n "$pat_file" ]; then
  src="flag"
elif [ -n "${LWY_PRIVATE_TERMS_PATTERN_FILE:-}" ]; then
  pat_file="$LWY_PRIVATE_TERMS_PATTERN_FILE"; src="env-file"
elif [ -n "${LWY_PRIVATE_TERMS_REGEX:-}" ]; then
  regex="$LWY_PRIVATE_TERMS_REGEX"; src="env-regex"
elif [ -f "$def_pat" ]; then
  pat_file="$def_pat"; src="default"
else
  echo "public-terms: no pattern source (--pattern-file or LWY_PRIVATE_TERMS_REGEX)" >&2
  exit 2
fi

tmp=$(mktemp)
trap 'rm -f "$tmp"' EXIT
if [ "$src" = "env-regex" ]; then
  printf '%s\n' "$regex" > "$tmp"
else
  if [ ! -f "$pat_file" ]; then echo "public-terms: pattern file missing: $pat_file" >&2; exit 2; fi
  grep -vE '^[[:space:]]*(#|$)' "$pat_file" > "$tmp" || true
  if [ ! -s "$tmp" ]; then echo "public-terms: no active pattern in $pat_file" >&2; exit 2; fi
fi
# grep exits 1 for a valid pattern with no match and 2 for an invalid ERE; only 2 is fatal.
rc=0
LC_ALL=C grep -E -f "$tmp" /dev/null >/dev/null 2>&1 || rc=$?
if [ "$rc" -eq 2 ]; then echo "public-terms: invalid regular expression in $src" >&2; exit 2; fi

pat_abs=""
if [ -n "$pat_file" ]; then
  pat_abs=$(cd "$(dirname "$pat_file")" && printf '%s/%s' "$(pwd)" "$(basename "$pat_file")")
fi

skipped() {
  b="${1##*/}"
  case "$b" in
    .git|LICENSE|LICENSE.*|LICENSE-*|*.lock|*-lock.yaml|*-lock.json|go.sum) return 0 ;;
  esac
  case "$1" in
    */.git/*|*fixtures/rejected/*) return 0 ;;
  esac
  return 1
}

abs_path() { (cd "$(dirname "$1")" && printf '%s/%s' "$(pwd)" "$(basename "$1")"); }

root=$(git rev-parse --show-toplevel 2>/dev/null || true)
if [ -n "$root" ]; then cd "$root"; fi # git lists root-relative paths
emit() {
  if [ "${#paths[@]}" -gt 0 ]; then
    # `${arr[@]+…}` keeps an empty array safe under `set -u` on Bash 3.2 (macOS).
    find ${paths[@]+"${paths[@]}"} -type f -print0 2>/dev/null
  elif [ -n "$root" ]; then
    git -C "$root" ls-files -z --cached --others --exclude-standard
  else
    find . -type f -print0 2>/dev/null
  fi
}

status=0
count=0
while IFS= read -r -d '' f; do
  [ -f "$f" ] || continue
  if skipped "$f"; then continue; fi
  if [ -n "$pat_abs" ] && [ "$(abs_path "$f")" = "$pat_abs" ]; then continue; fi
  LC_ALL=C grep -qI . "$f" 2>/dev/null || continue
  count=$((count + 1))
  hits=$(LC_ALL=C grep -HnIE -f "$tmp" "$f" 2>/dev/null || true)
  hits=$(printf '%s\n' "$hits" | grep -v 'public-terms:allow' || true)
  if [ -n "$hits" ]; then
    printf '%s\n' "$hits" >&2
    status=1
  fi
done < <(emit)

if [ "$count" -eq 0 ]; then
  echo "public-terms: examined zero text files under: ${paths[*]:-.}; check the paths" >&2
  exit 1
fi
if [ "$status" -eq 0 ]; then
  echo "public-terms: $count text file(s) free of the active private-term pattern ($src)"
fi
exit "$status"
