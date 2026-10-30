#!/usr/bin/env bash
# file-names check: every tracked Rust source file has a snake_case (or kebab-free) name.
#
# Rust module resolution maps `mod foo;` to foo.rs; a kebab-case file needs a
# `#[path = "foo-bar.rs"]` bridge. The family convention is snake_case names with plain mod
# declarations, so a hyphen in a tracked .rs basename is a finding. Directory names are not
# checked (crate directories are Cargo identity, not module file names).
#
# Run it from anywhere inside a repository; arguments default to the repository root. It
# needs only git: no network. Like the other checks it fails when it examined nothing, so a
# mistyped path cannot pass a gate.
set -euo pipefail

if [ "$#" -eq 0 ]; then
  set -- .
fi

roots=("$@")
examined=0
bad=0

for root in "${roots[@]}"; do
  if [ ! -d "$root" ]; then
    echo "file-names: not a directory: $root" >&2
    exit 2
  fi
  repo=$(git -C "$root" rev-parse --show-toplevel 2>/dev/null) || {
    echo "file-names: not inside a git repository: $root" >&2
    exit 2
  }
  while IFS= read -r f; do
    [ -n "$f" ] || continue
    examined=$((examined + 1))
    b=${f##*/}
    case "$b" in
      *-*)
        echo "$f: kebab-case Rust file name; rename it snake_case and use plain \`mod\`"
        bad=$((bad + 1))
        ;;
    esac
  done < <(git -C "$repo" ls-files -- '*.rs')
done

if [ "$examined" -eq 0 ]; then
  echo "file-names: examined zero .rs files" >&2
  exit 2
fi
if [ "$bad" -gt 0 ]; then
  echo "file-names: $bad kebab-case .rs file(s)" >&2
  exit 1
fi
