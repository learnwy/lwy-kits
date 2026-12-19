#!/usr/bin/env bash
# lwy-standards release script: one lockstep version per repository.
#
#   release/release.sh <version> <summary>     (run from the repository being released)
#
# 1. Refuses a dirty working tree, a malformed version, or a tag that already exists.
# 2. Sets <version> in every manifest the repository has: the root Cargo.toml's
#    [workspace.package] (or [package]) version, with Cargo.lock refreshed offline, and the root
#    package.json plus every pnpm workspace package (pnpm version -r, through corepack at the
#    version `packageManager` pins; pnpm-lock.yaml records no workspace versions). A repository
#    without manifests (a Swift package) only gets the changelog and the tag.
# 3. Prepends a CHANGELOG.md entry: the version, the date, the summary, and the subjects of the
#    commits since the previous v* tag (release commits excluded).
# 4. Commits "chore(release): v<version>" and creates the annotated tag
#    v<version> "lwy-<name> v<version>: <summary>", where <name> is the repository directory.
#
# It never pushes; it prints the two exact-ref pushes. Environment, read here at the host:
#   RELEASE_DATE     the entry date (default: today, YYYY-MM-DD)
#   RELEASE_TRAILER  a trailer line appended to the release commit (for agent-made releases)
set -euo pipefail

die() {
  echo "release: $*" >&2
  exit 1
}

[ $# -eq 2 ] || die "usage: release/release.sh <version> <summary>"
version=$1
summary=$2
[[ $version =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]] || die "version must be MAJOR.MINOR.PATCH, got '$version'"
[ -n "$summary" ] || die "summary must not be empty"

root=$(git rev-parse --show-toplevel) || die "not inside a git repository"
cd "$root"
tag="v$version"
name="lwy-$(basename "$root")"

[ -z "$(git status --porcelain)" ] || die "working tree is not clean; commit or stash first"
if git rev-parse -q --verify "refs/tags/$tag" >/dev/null; then
  die "tag $tag already exists"
fi

previous=$(git describe --tags --abbrev=0 --match 'v[0-9]*' 2>/dev/null || true)
range=${previous:+$previous..}HEAD
subjects=$(git log --no-merges --format='- %s (%h)' "$range" | grep -v '^- chore(release):' || true)
[ -n "$subjects" ] || die "no commits since ${previous:-the start of history}"

# Cargo: the root manifest's [workspace.package] or [package] version.
if [ -f Cargo.toml ]; then
  section=package
  grep -q '^\[workspace\.package\]' Cargo.toml && section=workspace.package
  awk -v section="[$section]" -v version="$version" '
    $0 == section { inside = 1; print; next }
    /^\[/ { inside = 0 }
    inside && !done && /^version[[:space:]]*=/ { print "version = \"" version "\""; done = 1; next }
    { print }
    END { if (!done) exit 3 }
  ' Cargo.toml >Cargo.toml.release || die "no version line in Cargo.toml [$section]"
  mv Cargo.toml.release Cargo.toml
  if [ -f Cargo.lock ]; then
    cargo update --workspace --offline --quiet || die "cargo could not refresh Cargo.lock offline"
  fi
fi

# pnpm: the root package.json and, in a workspace, every workspace package.
if [ -f package.json ]; then
  pnpm_args=(version "$version" --no-git-checks --allow-same-version)
  if [ -f pnpm-workspace.yaml ]; then
    pnpm_args+=(-r)
  else
    pnpm_args+=(--no-git-tag-version)
  fi
  COREPACK_ENABLE_DOWNLOAD_PROMPT=0 corepack pnpm "${pnpm_args[@]}" >/dev/null ||
    die "pnpm version failed"
fi

# Changelog: newest entry first, under the title.
date=${RELEASE_DATE:-$(date +%F)}
entry=$(printf '## %s — %s\n\n%s\n\n%s\n' "$tag" "$date" "$summary" "$subjects")
if [ -f CHANGELOG.md ]; then
  body=$(tail -n +2 CHANGELOG.md | sed '/./,$!d')
else
  body=""
fi
{
  printf '# Changelog\n\n%s\n' "$entry"
  [ -z "$body" ] || printf '\n%s\n' "$body"
} >CHANGELOG.md

# The tree was clean, so every change is this script's.
git add CHANGELOG.md
git diff --name-only | while IFS= read -r path; do git add -- "$path"; done
message="chore(release): $tag"
if [ -n "${RELEASE_TRAILER:-}" ]; then
  message=$(printf '%s\n\n%s\n\n%s' "$message" "$summary" "$RELEASE_TRAILER")
else
  message=$(printf '%s\n\n%s' "$message" "$summary")
fi
git commit -q -m "$message"
git tag -a "$tag" -m "$name $tag: $summary"

branch=$(git rev-parse --abbrev-ref HEAD)
oid=$(git rev-parse HEAD)
echo "released $name $tag at $oid"
echo "push: git push origin $oid:refs/heads/$branch && git push origin refs/tags/$tag"
