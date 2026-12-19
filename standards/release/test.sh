#!/usr/bin/env bash
# Self-check for release/release.sh against throwaway fixture repositories: a Cargo workspace
# with a pnpm workspace beside it, and a repository without manifests. Every assertion names
# what it checks; the first failure exits non-zero.
set -euo pipefail

script=$(cd "$(dirname "$0")" && pwd)/release.sh
scratch=$(mktemp -d)
trap 'rm -rf "$scratch"' EXIT

fail() {
  echo "release test: $*" >&2
  exit 1
}
check() { # check <description> <command...>
  local what=$1
  shift
  "$@" >/dev/null 2>&1 || fail "$what"
  echo "ok: $what"
}

git_init() {
  git init -q -b main "$1"
  git -C "$1" config user.name fixture
  git -C "$1" config user.email fixture@example.invalid
  git -C "$1" config commit.gpgsign false
  git -C "$1" config tag.gpgsign false
}

# A Cargo workspace plus a pnpm workspace, like lwy-design and lwy-web side by side.
repo=$scratch/fixture
git_init "$repo"
mkdir -p "$repo/crates/one/src" "$repo/packages/kit"
cat >"$repo/Cargo.toml" <<'TOML'
[workspace]
resolver = "3"
members = ["crates/one"]

[workspace.package]
version = "0.1.0"
edition = "2024"
TOML
cat >"$repo/crates/one/Cargo.toml" <<'TOML'
[package]
name = "fixture-one"
version.workspace = true
edition.workspace = true
TOML
echo 'pub fn one() -> u8 { 1 }' >"$repo/crates/one/src/lib.rs"
printf 'node_modules/\ntarget/\n' >"$repo/.gitignore"
pnpm_pin=$(jq -r .packageManager "$(dirname "$script")/../package.json")
cat >"$repo/package.json" <<JSON
{ "name": "fixture-root", "version": "0.1.0", "private": true, "packageManager": "$pnpm_pin" }
JSON
printf 'packages:\n  - packages/*\n' >"$repo/pnpm-workspace.yaml"
cat >"$repo/packages/kit/package.json" <<'JSON'
{ "name": "@fixture/kit", "version": "0.1.0", "private": true }
JSON
(cd "$repo" && cargo generate-lockfile --offline -q &&
  COREPACK_ENABLE_DOWNLOAD_PROMPT=0 corepack pnpm install --offline >/dev/null)
git -C "$repo" add -A
git -C "$repo" commit -q -m "feat(one): first"
git -C "$repo" tag -a v0.1.0 -m "lwy-fixture v0.1.0: first"
echo 'pub fn two() -> u8 { 2 }' >>"$repo/crates/one/src/lib.rs"
git -C "$repo" commit -q -am "fix(one): second"

(cd "$repo" && touch untracked && ! "$script" 0.2.0 "refused" >/dev/null 2>&1) || fail "a dirty tree is refused"
echo "ok: a dirty tree is refused"
rm "$repo/untracked"
(cd "$repo" && ! "$script" 0.1.0 "again" >/dev/null 2>&1) || fail "an existing tag is refused"
echo "ok: an existing tag is refused"
(cd "$repo" && ! "$script" 1.2 "short" >/dev/null 2>&1) || fail "a malformed version is refused"
echo "ok: a malformed version is refused"

(cd "$repo" && RELEASE_DATE=2026-01-02 RELEASE_TRAILER="Co-Authored-By: Fixture <fixture@example.invalid>" \
  "$script" 0.2.0 "Second fixture release" >/dev/null) || fail "the release runs"
check "Cargo.toml carries the new workspace version" grep -qx 'version = "0.2.0"' "$repo/Cargo.toml"
check "Cargo.lock records the member at the new version" \
  bash -c "grep -A1 -x 'name = \"fixture-one\"' '$repo/Cargo.lock' | grep -qx 'version = \"0.2.0\"'"
check "the root package.json carries the new version" test "$(jq -r .version "$repo/package.json")" = 0.2.0
check "the workspace package.json carries the new version" test "$(jq -r .version "$repo/packages/kit/package.json")" = 0.2.0
check "pnpm-lock.yaml needs no change for the new versions" \
  bash -c "cd '$repo' && COREPACK_ENABLE_DOWNLOAD_PROMPT=0 corepack pnpm install --frozen-lockfile --offline"
check "the changelog entry has the version and date" grep -qx '## v0.2.0 — 2026-01-02' "$repo/CHANGELOG.md"
check "the changelog entry has the summary" grep -qx 'Second fixture release' "$repo/CHANGELOG.md"
check "the changelog lists the commits since the previous tag" grep -q '^- fix(one): second (' "$repo/CHANGELOG.md"
check "the changelog leaves out commits before the previous tag" bash -c "! grep -q 'feat(one): first' '$repo/CHANGELOG.md'"
check "the release commit is the new HEAD" test "$(git -C "$repo" log -1 --format=%s)" = "chore(release): v0.2.0"
check "the release commit carries the trailer as a git trailer" \
  test "$(git -C "$repo" log -1 --format='%(trailers:key=Co-Authored-By,valueonly)' | head -1)" = "Fixture <fixture@example.invalid>"
check "the tag is annotated with the repository name and summary" \
  test "$(git -C "$repo" tag -l --format='%(objecttype) %(contents:subject)' v0.2.0)" = "tag lwy-fixture v0.2.0: Second fixture release"
check "the tree is clean after the release" test -z "$(git -C "$repo" status --porcelain)"

echo 'pub fn three() -> u8 { 3 }' >>"$repo/crates/one/src/lib.rs"
git -C "$repo" commit -q -am "feat(one): third"
(cd "$repo" && RELEASE_DATE=2026-02-03 "$script" 0.3.0 "Third fixture release" >/dev/null) || fail "a second release runs"
check "the newest entry comes first" test "$(grep -m1 '^## ' "$repo/CHANGELOG.md")" = "## v0.3.0 — 2026-02-03"
check "the older entry is kept" grep -qx '## v0.2.0 — 2026-01-02' "$repo/CHANGELOG.md"
check "release commits are not listed as changes" bash -c "! grep -q 'chore(release)' '$repo/CHANGELOG.md'"

# A repository without manifests (a Swift package) gets only the changelog and the tag.
plain=$scratch/swiftkit
git_init "$plain"
echo "// swift" >"$plain/Kit.swift"
git -C "$plain" add -A
git -C "$plain" commit -q -m "feat(kit): start"
(cd "$plain" && RELEASE_DATE=2026-01-02 "$script" 0.1.0 "First" >/dev/null) || fail "a manifest-free release runs"
check "a manifest-free release writes the changelog" grep -qx '## v0.1.0 — 2026-01-02' "$plain/CHANGELOG.md"
check "a manifest-free release is tagged" git -C "$plain" rev-parse -q --verify refs/tags/v0.1.0

echo "release script: all checks passed"
