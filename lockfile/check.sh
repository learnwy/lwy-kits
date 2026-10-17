#!/usr/bin/env bash
# lockfile-check: every package in the given pnpm lockfiles comes from the public registry.
# A library lockfile must not record an organization-internal registry host (standing decision
# 5: private origin never enters a library), and a hosted CI runner can only reach the public one.
#
# A registry package's `resolution` holds only its integrity hash, so it names no host: the
# configured registry (`.npmrc`, pinned to the public one) serves it. A `tarball:` URL must be on
# the public registry; a git or directory resolution is refused. Workspace and `link:`
# dependencies have no `resolution` and pass.
#
#   lockfile/check.sh <pnpm-lock.yaml>...
set -euo pipefail

PUBLIC="https://registry.npmjs.org/"

if [ "$#" -eq 0 ]; then
  echo "usage: lockfile/check.sh <pnpm-lock.yaml>..." >&2
  exit 2
fi

status=0
for lockfile in "$@"; do
  # A missing or empty lockfile examined nothing; the grep below would otherwise pass it.
  if [ ! -f "$lockfile" ] || ! grep -q '^lockfileVersion:' "$lockfile"; then
    echo "$lockfile: not a pnpm lockfile (missing, or no lockfileVersion); examined zero packages" >&2
    status=1
    continue
  fi
  # pnpm writes each resolution as a one-line flow map: `resolution: {integrity: …, tarball: …}`.
  foreign=$(grep -E '^[[:space:]]+resolution: \{' "$lockfile" |
    grep -E 'tarball:|repo:|directory:' |
    sed -E 's/.*(tarball|repo|directory): ([^,}]+).*/\2/' |
    grep -v "^$PUBLIC" || true)
  if [ -n "$foreign" ]; then
    count=$(printf '%s\n' "$foreign" | grep -c .)
    sources=$(printf '%s\n' "$foreign" | sed -E 's#^([a-z+]+://[^/]+).*#\1#' | sort -u | tr '\n' ' ')
    echo "$lockfile: $count packages do not come from $PUBLIC ($sources)" >&2
    echo "  pin registry=$PUBLIC in .npmrc and reinstall with pnpm" >&2
    status=1
  fi
done
exit "$status"
