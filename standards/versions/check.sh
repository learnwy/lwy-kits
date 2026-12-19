#!/usr/bin/env bash
# versions-check: every versioned dependency pin in the given files equals the one version
# catalog (versions/catalog.yaml). Each argument is a pnpm-workspace.yaml, whose `catalog:` block
# is checked, or a package.json, whose `dependencies` and `devDependencies` are checked. A
# `link:`, `workspace:`, or `catalog:` value names no version and passes.
#
#   versions/check.sh <pnpm-workspace.yaml | package.json>...
set -euo pipefail

here=$(cd "$(dirname "$0")" && pwd)
catalog="${LWY_VERSION_CATALOG:-$here/catalog.yaml}"

if [ "$#" -eq 0 ]; then
  echo "usage: versions/check.sh <pnpm-workspace.yaml | package.json>..." >&2
  exit 2
fi

# Prints `name version` for each entry of a pnpm-workspace.yaml's top-level `catalog:` block.
catalog_entries() {
  awk '
    /^catalog:[[:space:]]*$/ { inside = 1; next }
    inside && /^[^[:space:]#]/ { inside = 0 }
    inside && /^[[:space:]]+[^[:space:]#]/ {
      line = $0
      sub(/^[[:space:]]+/, "", line)
      sub(/[[:space:]]+#.*$/, "", line)
      split_at = index(line, ": ")
      if (split_at == 0) next
      name = substr(line, 1, split_at - 1)
      value = substr(line, split_at + 2)
      gsub(/^["\x27]|["\x27]$/, "", name)
      gsub(/^["\x27]|["\x27]$/, "", value)
      print name, value
    }
  ' "$1"
}

# Prints `name version` for each dependency and devDependency of a package.json.
manifest_entries() {
  jq -r '((.dependencies // {}) + (.devDependencies // {})) | to_entries[] | "\(.key) \(.value)"' "$1"
}

shared=$(catalog_entries "$catalog")
if [ -z "$shared" ]; then
  echo "$catalog: no catalog entries" >&2
  exit 2
fi

status=0
for file in "$@"; do
  if [ ! -f "$file" ]; then
    echo "$file: no such file" >&2
    exit 2
  fi
  case "$file" in
    *.json) entries=$(manifest_entries "$file") ;;
    *) entries=$(catalog_entries "$file") ;;
  esac
  # A file with no pins proves nothing: a moved catalog block or a misnamed file must fail.
  if [ -z "$entries" ]; then
    echo "$file: examined zero dependency pins; check the file and its catalog: block" >&2
    status=1
  fi
  while read -r name version; do
    [ -n "$name" ] || continue
    case "$version" in link:* | workspace:* | catalog:*) continue ;; esac
    expected=$(printf '%s\n' "$shared" | awk -v n="$name" '$1 == n { print $2 }')
    if [ -z "$expected" ]; then
      echo "$file: $name $version is not in the version catalog ($catalog)" >&2
      status=1
    elif [ "$expected" != "$version" ]; then
      echo "$file: $name is $version, the version catalog pins $expected" >&2
      status=1
    fi
  done <<<"$entries"
done
if [ "$status" -ne 0 ]; then
  echo "  align the pin with lwy-standards versions/catalog.yaml (add or bump it there first)" >&2
fi
exit "$status"
