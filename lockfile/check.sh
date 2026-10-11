#!/usr/bin/env bash
# lockfile-check: every `resolved` URL in the given npm lockfiles is on the public registry.
# A library lockfile must not record an organization-internal registry host (standing decision
# 5: private origin never enters a library), and a hosted CI runner can only reach the public one.
#
#   lockfile/check.sh <package-lock.json>...
set -euo pipefail

PUBLIC="https://registry.npmjs.org/"

if [ "$#" -eq 0 ]; then
  echo "usage: lockfile/check.sh <package-lock.json>..." >&2
  exit 2
fi

status=0
for lockfile in "$@"; do
  # Workspace members are links to a local path (`"link": true`), not downloads.
  foreign=$(jq -r '.. | objects | select(.link != true) | .resolved? // empty' "$lockfile" |
    grep -v "^$PUBLIC" || true)
  if [ -n "$foreign" ]; then
    count=$(printf '%s\n' "$foreign" | grep -c .)
    hosts=$(printf '%s\n' "$foreign" | sed -E 's#^([a-z+]+://[^/]+).*#\1#' | sort -u | tr '\n' ' ')
    echo "$lockfile: $count resolved URLs are not on $PUBLIC ($hosts)" >&2
    echo "  regenerate with NPM_CONFIG_REGISTRY=$PUBLIC and a fresh cache" >&2
    status=1
  fi
done
exit "$status"
