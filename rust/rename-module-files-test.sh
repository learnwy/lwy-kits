#!/usr/bin/env bash
# Fixture test for rust/rename-module-files.sh. Builds throwaway git repositories in a
# temp dir; the Rust cases are compiled and tested with cargo (no dependencies).
set -euo pipefail

here=$(cd "$(dirname "$0")" && pwd)
TOOL="$here/rename-module-files.sh"
root=$(mktemp -d)
trap 'rm -rf "$root"' EXIT
passed=0

ok()   { echo "ok: $1"; passed=$((passed + 1)); }
fail() { echo "FAIL: $1" >&2; exit 1; }

# $1 fixture dir; $2 failure description.
cargo_green() {
  (cd "$1" && CARGO_BUILD_JOBS=2 cargo test --quiet --offline 2>cargo.err) \
    || { echo "---- cargo stderr ----" >&2; cat "$1/cargo.err" >&2; fail "$2"; }
}

new_repo() { # $1 name -> prints dir
  local d=$root/$1
  mkdir -p "$d"
  git -C "$d" init -q
  git -C "$d" config user.email t@example.com
  git -C "$d" config user.name t
  printf '[package]\nname = "%s"\nversion = "0.0.0"\nedition = "2024"\n[dependencies]\n' "$1" > "$d/Cargo.toml"
  printf 'target/\nCargo.lock\n' > "$d/.gitignore"
  printf '%s' "$d"
}

commit_all() { git -C "$1" add . && git -C "$1" commit -q --allow-empty -m fixture; }

# 1. zero inputs
d=$(new_repo empty)
printf 'hello\n' > "$d/README.md"
commit_all "$d"
if out=$("$TOOL" "$d" 2>&1); then fail "zero .rs files must be refused"; fi
printf '%s' "$out" | grep -qF 'examined zero' || fail "zero-input message: $out"
ok "refuses a tree with zero tracked .rs files"

# 2. dirty tree
d=$(new_repo dirty)
mkdir -p "$d/src"; printf 'pub fn a() {}\n' > "$d/src/lib.rs"
commit_all "$d"
printf 'pub fn a() { let _z = 1; }\n' > "$d/src/lib.rs"
if "$TOOL" "$d" >/dev/null 2>&1; then fail "dirty tree must be refused"; fi
ok "refuses a dirty working tree"

# 3. aligned tree is a no-op
d=$(new_repo aligned)
mkdir -p "$d/src"
printf 'mod foo;\npub fn top() { foo::run(); }\n' > "$d/src/lib.rs"
printf 'pub fn run() {}\n' > "$d/src/foo.rs"
commit_all "$d"
out=$("$TOOL" "$d" 2>&1) || true
printf '%s' "$out" | grep -qF 'No work' || fail "aligned tree should be no-work: $out"
ok "already-aligned tree reports no work"

# 4. kebab bridge removed
d=$(new_repo bridge)
mkdir -p "$d/src"
printf '#[path = "foo-bar.rs"]\nmod foo_bar;\npub fn v() { foo_bar::v(); }\n' > "$d/src/lib.rs"
printf 'pub fn v() {}\n' > "$d/src/foo-bar.rs"
commit_all "$d"
"$TOOL" "$d" | grep -qF 'RENAME' || fail "dry-run should plan a rename"
[ -f "$d/src/foo-bar.rs" ] || fail "dry-run must not change files"
"$TOOL" --apply "$d" >/dev/null
[ -f "$d/src/foo_bar.rs" ] || fail "file renamed"
[ ! -e "$d/src/foo-bar.rs" ] || fail "old file removed"
! grep -q '#\[path' "$d/src/lib.rs" || fail "bridge attribute removed"
grep -q '^mod foo_bar;' "$d/src/lib.rs" || fail "plain mod declaration present"
commit_all "$d"
cargo_green "$d" "bridge compiles and tests after rename"
ok "kebab file renamed and bridge attribute dropped"

# 5. integration-test support helper (literal rewrite, attr stays)
d=$(new_repo support)
mkdir -p "$d/tests/support" "$d/src"
printf 'pub fn lib_() {}\n' > "$d/src/lib.rs"
printf '#[path = "support/help-me.rs"]\nmod help_me;\n#[test]\nfn t() { help_me::h(); }\n' > "$d/tests/it.rs"
printf 'pub fn h() {}\n' > "$d/tests/support/help-me.rs"
commit_all "$d"
"$TOOL" --apply "$d" >/dev/null
[ -f "$d/tests/support/help_me.rs" ] || fail "support file renamed"
grep -q '#\[path = "support/help_me.rs"\]' "$d/tests/it.rs" || fail "attr literal rewritten and kept"
commit_all "$d"
cargo_green "$d" "support helper compiles after rewrite"
ok "shared test helper: literal rewritten, attribute retained"

# 6. flat *_tests.rs companion moves into the module dir
d=$(new_repo flat)
mkdir -p "$d/src"
printf 'mod w;\n' > "$d/src/lib.rs"
printf 'pub fn w() {}\n#[cfg(test)]\n#[path = "w_tests.rs"]\nmod tests;\n' > "$d/src/w.rs"
printf 'use super::*;\n#[test]\nfn q() { w(); }\n' > "$d/src/w_tests.rs"
commit_all "$d"
"$TOOL" --apply "$d" >/dev/null
[ -f "$d/src/w/tests.rs" ] || fail "companion moved into module dir"
[ ! -e "$d/src/w_tests.rs" ] || fail "flat companion removed"
! grep -q '#\[path' "$d/src/w.rs" || fail "attribute dropped after move"
commit_all "$d"
cargo_green "$d" "moved companion compiles and runs"
ok "flat test companion moved to module dir and attr dropped"

# 7. crate-root fixture dir keeps its load-bearing attribute
d=$(new_repo crate_root)
mkdir -p "$d/tests/it" "$d/src"
printf 'pub fn l() {}\n' > "$d/src/lib.rs"
printf '#[path = "it/fix.rs"]\nmod fix;\n#[test]\nfn t() { fix::f(); }\n' > "$d/tests/it.rs"
printf 'pub fn f() {}\n' > "$d/tests/it/fix.rs"
commit_all "$d"
"$TOOL" --apply "$d" >/dev/null
grep -q '#\[path = "it/fix.rs"\]' "$d/tests/it.rs" || fail "crate-root fixture attr must stay"
[ -f "$d/tests/it/fix.rs" ] || fail "fixture dir untouched"
commit_all "$d"
cargo_green "$d" "crate-root fixture still compiles"
ok "integration-test crate-root attribute is kept"

# 8. collision refused
d=$(new_repo collision)
mkdir -p "$d/src"
printf '#[path = "dup-name.rs"]\nmod dup_name;\n' > "$d/src/lib.rs"
printf 'pub fn a() {}\n' > "$d/src/dup-name.rs"
printf 'pub fn b() {}\n' > "$d/src/dup_name.rs"
commit_all "$d"
if "$TOOL" --apply "$d" >/dev/null 2>&1; then fail "collision must be refused"; fi
ok "rename target collision refused"

# 9. idempotent
d=$root/reapply
cp -R "$root/bridge" "$d"
git -C "$d" clean -fdq
git -C "$d" commit -q --allow-empty -m reopen
"$TOOL" --apply "$d" >/dev/null
out=$("$TOOL" "$d" 2>&1) || true
printf '%s' "$out" | grep -qF 'No work' || fail "second apply should be no-work: $out"
ok "second run reports no work"

# 10. --mod-layout migrates x/mod.rs
d=$(new_repo modlayout)
mkdir -p "$d/src/x"
printf 'mod x;\npub fn z() { x::z(); }\n' > "$d/src/lib.rs"
printf 'mod a;\npub use a::z;\n' > "$d/src/x/mod.rs"
printf 'pub fn z() {}\n' > "$d/src/x/a.rs"
commit_all "$d"
"$TOOL" --apply --mod-layout "$d" >/dev/null
[ -f "$d/src/x.rs" ] || fail "x.rs created"
[ ! -e "$d/src/x/mod.rs" ] || fail "x/mod.rs removed"
grep -q '^mod x;' "$d/src/lib.rs" || fail "parent declaration unchanged"
commit_all "$d"
cargo_green "$d" "migrated layout compiles"
ok "x/mod.rs migrated to x.rs"

# 11. --attrs-only touches only currently-redundant attributes
d=$(new_repo attrsonly)
mkdir -p "$d/src/y"
printf 'mod y;\n#[path = "kebab-bridge.rs"]\nmod kebab_bridge;\n' > "$d/src/lib.rs"
printf '#[path = "y/redundant.rs"]\nmod redundant;\npub fn r2() { redundant::r(); }\n' > "$d/src/y.rs"
printf 'pub fn r() {}\n' > "$d/src/y/redundant.rs"
printf 'pub fn k() {}\n' > "$d/src/kebab-bridge.rs"
commit_all "$d"
"$TOOL" --attrs-only --apply "$d" >/dev/null
[ -f "$d/src/kebab-bridge.rs" ] || fail "attrs-only must not rename files"
! grep -q 'y/redundant.rs' "$d/src/y.rs" || fail "redundant attr deleted"
grep -q 'kebab-bridge.rs' "$d/src/lib.rs" || fail "kebab bridge attr kept until rename run"
commit_all "$d"
cargo_green "$d" "attrs-only tree compiles"
ok "--attrs-only removes only redundant attributes"

# 12. kebab sibling declared from a non-root host moves into the host stem dir
d=$(new_repo sibling)
mkdir -p "$d/src"
printf 'mod verify;\n' > "$d/src/lib.rs"
printf '#[path = "sub-thing.rs"]\nmod sub_thing;\npub fn run() { sub_thing::v(); }\n' > "$d/src/verify.rs"
printf 'pub fn v() {}\n' > "$d/src/sub-thing.rs"
commit_all "$d"
"$TOOL" --apply "$d" >/dev/null
[ -f "$d/src/verify/sub_thing.rs" ] || fail "sibling moved into host stem dir"
[ ! -e "$d/src/sub-thing.rs" ] || fail "old sibling location removed"
! grep -q '#\[path' "$d/src/verify.rs" || fail "host attr dropped"
commit_all "$d"
cargo_green "$d" "sibling move compiles and resolves"
ok "kebab sibling module moved to the host stem dir"

# 13. renamed file content that names its own old path
d=$(new_repo selfref)
mkdir -p "$d/tests" "$d/src"
printf 'pub fn l() {}\n' > "$d/src/lib.rs"
printf 'const SELF: &str = "tests/self-name.rs";\n#[test]\nfn t() { assert!(SELF.ends_with("self_name.rs")); }\n' \
  > "$d/tests/self-name.rs"
commit_all "$d"
"$TOOL" --apply "$d" >/dev/null
[ -f "$d/tests/self_name.rs" ] || fail "self-ref file renamed"
grep -q 'tests/self_name.rs' "$d/tests/self_name.rs" || fail "content rewritten at the new path"
commit_all "$d"
cargo_green "$d" "self-referencing content survives rename"
ok "renamed file keeps its own path reference current"

echo
echo "rename-module-files-test: $passed checks passed"
