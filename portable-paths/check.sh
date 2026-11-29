#!/usr/bin/env bash
# portable-paths check: tracked source, scripts, and config must not hardcode host user home paths.
#
# Hardcoding `/Users/<name>/...`, `/home/<name>/...`, or `C:\Users\<name>\...` couples a script or
# source file to one machine or worktree. Resolve paths from the script/manifest (`__file__`,
# `import.meta.url`, `CARGO_MANIFEST_DIR`), repository root, CLI arguments, or environment
# variables instead.
#
# - files come from `git ls-files` (tracked plus untracked, minus ignored);
# - checked extensions: .rs .ts .tsx .mjs .js .py .sh .swift .kt .kts .toml .json .yml .yaml;
# - dependency/build output (`node_modules`, `dist`, `target`, `build`, `.build`) and `fixtures/`
#   are skipped;
# - generated files ("generated" and "do not edit" in the first five lines, or
#   `linguist-generated` in `.gitattributes`) are skipped;
# - an intentional synthetic test fixture line may carry `portable-paths:allow`.
#
#   portable-paths/check.sh [path...]
set -euo pipefail

MARKER_LINES=5
PATTERN='(/Users/[A-Za-z0-9._-]+/|/home/[A-Za-z0-9._-]+/|[A-Za-z]:\\Users\\[A-Za-z0-9._-]+\\)'

root=$(git rev-parse --show-toplevel 2>/dev/null) || {
  echo "portable-paths: not inside a git repository" >&2
  exit 2
}
cd "$root"
if [ "$#" -eq 0 ]; then
  set -- .
fi

is_checked() {
  case "$1" in
    *.rs | *.ts | *.tsx | *.mjs | *.js | *.py | *.sh | *.swift | *.kt | *.kts | *.toml | *.json | *.yml | *.yaml) ;;
    *) return 1 ;;
  esac
  case "/$1/" in
    */node_modules/* | */dist/* | */target/* | */build/* | */.build/* | */fixtures/*) return 1 ;;
  esac
}

is_generated() {
  local head
  head=$(head -n "$MARKER_LINES" "$1" | tr '[:upper:]' '[:lower:]')
  case "$head" in
    *generated*) ;;
    *) return 1 ;;
  esac
  case "$head" in
    *"do not edit"*) return 0 ;;
    *) return 1 ;;
  esac
}

is_marked_generated() {
  case "$(git check-attr linguist-generated -- "$1")" in
    *": linguist-generated: set" | *": linguist-generated: true") return 0 ;;
    *) return 1 ;;
  esac
}

status=0
checked=0
while IFS= read -r -d '' path; do
  [ -f "$path" ] || continue
  is_checked "$path" || continue
  checked=$((checked + 1))
  matches=$(grep -nE "$PATTERN" "$path" | grep -v 'portable-paths:allow' || true)
  if [ -n "$matches" ] && ! is_generated "$path" && ! is_marked_generated "$path"; then
    while IFS= read -r line; do
      echo "$path:$line (hardcoded host user path; resolve from script/manifest, repo root, or env)" >&2
    done <<< "$matches"
    status=1
  fi
done < <(git ls-files -z --cached --others --exclude-standard -- "$@" | sort -zu)

if [ "$checked" -eq 0 ]; then
  echo "portable-paths: examined zero files under: $*; check the paths" >&2
  exit 1
fi
if [ "$status" -eq 0 ]; then
  echo "portable-paths: $checked files free of hardcoded host user paths"
fi
exit "$status"
