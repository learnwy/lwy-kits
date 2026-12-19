#!/usr/bin/env bash
# folder-layout check: a folder holds at most 8 maintained source files directly.
#
# A folder a reader must scroll through has lost the at-a-glance property the rule protects;
# one screen shares its height with navigation, tabs, toolbars, and spacing, so eight siblings
# is the visible slice. The rules match lwy's `lwy-codecheck` folder-layout test:
#
# - files come from `git ls-files` (tracked plus untracked, minus ignored), so lockfiles,
#   build output, and anything else the repository ignores never count;
# - only source extensions count: .rs .ts .tsx .mjs .js .css .swift (a lockfile, JSON, YAML,
#   TOML, or Markdown file is not source);
# - a path with a `node_modules`, `dist`, `target`, `build`, or `.build` segment is dependency or
#   build output;
# - a generated file is exempt when its first five lines say both "generated" and "do not edit"
#   (any case), or when `.gitattributes` marks it `linguist-generated`;
# - a repository may whitelist a resource tree (icon sets, translation catalogs, design
#   resources, and similar data-shaped folders) by marking it `lwy-folder-layout-ignore` in
#   `.gitattributes`; git attributes do not descend from a bare directory pattern, so a whole
#   subtree uses `path/**` (direct files only: `path/*`); each project declares its own paths
#   and the rule itself ships no entries;
# - only the files sitting directly in a folder count: descendants contribute to their own
#   folder, never to an ancestor.
#
# Run it from anywhere inside the repository; paths default to the repository root. It needs
# only git, awk, sort, uniq, and head: no network.
#
#   folder-layout/check.sh [path...]
set -euo pipefail

MAX_FILES=8
MARKER_LINES=5

root=$(git rev-parse --show-toplevel 2>/dev/null) || {
  echo "folder-layout: not inside a git repository" >&2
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

# Whether `.gitattributes` whitelists the path for this rule (set or true). A directory
# pattern marks every file it contains, so a resource tree is exempted with one line.
is_folder_ignored() {
  case "$(git check-attr lwy-folder-layout-ignore -- "$1")" in
    *": lwy-folder-layout-ignore: set" | *": lwy-folder-layout-ignore: true") return 0 ;;
    *) return 1 ;;
  esac
}

status=0
checked=0
dir_list=$(mktemp)
trap 'rm -f "$dir_list"' EXIT

# One NUL-delimited direct-parent path per maintained (non-generated) source file.
while IFS= read -r -d '' path; do
  [ -f "$path" ] || continue
  is_source "$path" || continue
  checked=$((checked + 1))
  if ! is_generated "$path" && ! is_marked_generated "$path" && ! is_folder_ignored "$path"; then
    dir=${path%/*}
    [ "$dir" = "$path" ] && dir=.
    printf '%s\0' "$dir" >>"$dir_list"
  fi
done < <(git ls-files -z --cached --others --exclude-standard -- "$@" | sort -zu)

# A gate that examined nothing proves nothing: a mistyped path or a moved tree must fail here,
# not pass silently.
if [ "$checked" -eq 0 ]; then
  echo "folder-layout: examined zero source files under: $*; check the paths" >&2
  exit 1
fi

# BSD uniq has no NUL mode: keep NUL through sort (no -u: repeated directory entries are the
# counts), then reduce line-based with uniq -c.
folders=$(sort -z "$dir_list" | tr '\0' '\n' | uniq | grep -c . || true)
violations=$(sort -z "$dir_list" | tr '\0' '\n' | uniq -c | awk -v max="$MAX_FILES" '$1 > max')
if [ -n "$violations" ]; then
  printf '%s\n' "$violations" | while read -r count dir; do
    echo "$dir: $count source files (max $MAX_FILES); split the folder by responsibility" >&2
  done
  status=1
else
  echo "folder-layout: $checked source files across $folders folders within $MAX_FILES files each"
fi
exit "$status"
