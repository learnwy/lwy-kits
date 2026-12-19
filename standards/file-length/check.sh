#!/usr/bin/env bash
# file-length check: a maintained source file has at most 400 lines.
#
# A long file usually mixes several reasons to change; the limit is the review signal that asks
# for a split by responsibility. The rules match lwy's `lwy-codecheck` file-length test:
#
# - files come from `git ls-files` (tracked plus untracked, minus ignored), so lockfiles,
#   build output, and anything else the repository ignores never count;
# - only source extensions count: .rs .ts .tsx .mjs .js .css .swift (a lockfile, JSON, YAML,
#   TOML, or Markdown file is not source);
# - a path with a `node_modules`, `dist`, `target`, `build`, or `.build` segment is dependency or
#   build output;
# - a generated file is exempt when its first five lines say both "generated" and "do not edit"
#   (any case): its generator and a committed-equals-fresh test own those bytes. Output whose
#   header a generator does not let you write (a documentation tool's stylesheet) is marked
#   instead with the standard git attribute in `.gitattributes`: `docs/api/** linguist-generated`;
# - a line is counted the way Rust's `str::lines` counts it (a final line without a newline
#   counts).
#
# Run it from anywhere inside the repository; paths default to the repository root. It needs
# only git, awk, and head: no network.
#
#   file-length/check.sh [path...]
set -euo pipefail

MAX_LINES=400
MARKER_LINES=5

root=$(git rev-parse --show-toplevel 2>/dev/null) || {
  echo "file-length: not inside a git repository" >&2
  exit 2
}
cd "$root"
if [ "$#" -eq 0 ]; then
  set -- .
fi

# Whether a path is maintained source: a counted extension outside dependency/build output.
is_source() {
  case "$1" in
    *.rs | *.ts | *.tsx | *.mjs | *.js | *.css | *.swift) ;;
    *) return 1 ;;
  esac
  case "/$1/" in
    */node_modules/* | */dist/* | */target/* | */build/* | */.build/*) return 1 ;;
  esac
}

# Whether the file declares itself generated in its leading lines.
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

# Whether `.gitattributes` marks the path linguist-generated (set or true).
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
  is_source "$path" || continue
  checked=$((checked + 1))
  lines=$(awk 'END { print NR }' "$path")
  # The generated checks run only for an over-limit file: one git call per offender, not per file.
  if [ "$lines" -gt "$MAX_LINES" ] && ! is_generated "$path" && ! is_marked_generated "$path"; then
    echo "$path: $lines lines (max $MAX_LINES); split the file by responsibility" >&2
    status=1
  fi
done < <(git ls-files -z --cached --others --exclude-standard -- "$@" | sort -zu)

# A gate that examined nothing proves nothing: a mistyped path or a moved tree must fail here,
# not pass silently.
if [ "$checked" -eq 0 ]; then
  echo "file-length: examined zero source files under: $*; check the paths" >&2
  exit 1
fi
if [ "$status" -eq 0 ]; then
  echo "file-length: $checked source files within $MAX_LINES lines"
fi
exit "$status"
