#!/usr/bin/env bash
# make loop check: a `for` loop in a Makefile recipe stops at its first failing iteration.
#
# A shell `for` loop's status is its last iteration's, so `for x in a b; do run $x; done` passes
# when `run a` failed. `.SHELLFLAGS := -eu -o pipefail -c` would stop it, but GNU Make 3.81 (the
# one macOS ships) ignores `.SHELLFLAGS`, so a Makefile cannot rely on it. Each recipe line that
# holds a `for … in` loop must therefore say so itself: `set -e` (any `set -…e…` form) before the
# loop, or `|| exit 1` inside it.
#
# A recipe line is joined with its `\` continuations first, so a loop split over lines counts as
# one. Variable and rule lines (no leading tab) are not recipes.
#
#   make/loop-check.sh <Makefile | *.mk>...
set -euo pipefail

if [ "$#" -eq 0 ]; then
  echo "usage: make/loop-check.sh <Makefile | *.mk>..." >&2
  exit 2
fi

status=0
checked=0
for file in "$@"; do
  if [ ! -f "$file" ]; then
    echo "$file: no such file" >&2
    exit 2
  fi
  checked=$((checked + 1))
  # Prints `line<TAB>text` for each recipe line holding an unguarded `for … in` loop.
  hits=$(awk '
    function flush() {
      if (text != "" && recipe && text ~ /(^|[^A-Za-z0-9_])for[ \t]+[A-Za-z_][A-Za-z0-9_]*[ \t]+in([ \t]|$)/ \
          && text ~ /;[ \t]*do([ \t]|$)/ && text !~ /set[ \t]+-[a-z]*e/ && text !~ /\|\|[ \t]*exit[ \t]+[1-9]/) {
        sub(/^[ \t@-]+/, "", first)
        printf "%d\t%s\n", start, first
      }
      text = ""
    }
    {
      line = $0
      if (text == "") { start = NR; first = line; recipe = (substr(line, 1, 1) == "\t") }
      continued = (line ~ /\\$/)
      if (continued) sub(/\\$/, "", line)
      text = text " " line
      if (!continued) flush()
    }
    END { flush() }
  ' "$file")
  while IFS=$'\t' read -r line text; do
    [ -n "$line" ] || continue
    echo "$file:$line: a for loop without \`set -e\` or \`|| exit 1\` passes when an iteration fails: $text" >&2
    status=1
  done <<<"$hits"
done

if [ "$status" -ne 0 ]; then
  echo "  start the recipe line with \`set -e;\` (Make 3.81 ignores .SHELLFLAGS)" >&2
else
  echo "make loop check: $checked Makefiles, every recipe for loop stops on failure"
fi
exit "$status"
