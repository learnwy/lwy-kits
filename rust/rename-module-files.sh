#!/usr/bin/env bash
#
# rename-module-files.sh — migrate a Rust repository from kebab-case module file names to
# snake_case, drop the `#[path]` bridges the migration makes redundant, flatten
# `#[path]`-loaded `*_tests.rs` companions into the module's own directory, and (with
# --mod-layout) migrate `x/mod.rs` to the 2018 `x.rs` + `x/` layout.
#
# Dry-run by default: prints the full plan, changes nothing. `--apply` performs it.
# Refuses: non-git cwd, a dirty tree, an existing target (collision), zero tracked .rs
# files. Idempotent: a second run reports no work.
#
# Needs only git and awk, like the other lwy-standards tools. Never wired into a gate;
# the companion rename-module-files-test.sh is the only automated caller.

set -euo pipefail

APPLY=0
MOD_LAYOUT=0
ATTRS_ONLY=0

usage() {
  cat >&2 <<'USAGE'
usage: rename-module-files.sh [--apply] [--mod-layout] [--attrs-only] [repository-path]
  (no flags)    dry run: print the plan, change nothing
  --apply       perform the renames, moves, and attribute edits
  --mod-layout  also migrate x/mod.rs to x.rs (2018 layout)
  --attrs-only  only delete #[path] attributes already redundant today (warm-up)
USAGE
}

REPO_ARG="."
while [ $# -gt 0 ]; do
  case "$1" in
    --apply) APPLY=1 ;;
    --mod-layout) MOD_LAYOUT=1 ;;
    --attrs-only) ATTRS_ONLY=1 ;;
    -h|--help) usage; exit 0 ;;
    --*) usage; exit 2 ;;
    *) REPO_ARG=$1 ;;
  esac
  shift
done

REPO=$(cd "$REPO_ARG" && git rev-parse --show-toplevel 2>/dev/null) \
  || { echo "error: not inside a git repository" >&2; exit 2; }
cd "$REPO"

if [ -n "$(git status --porcelain)" ]; then
  echo "error: working tree is not clean; commit or stash existing changes first" >&2
  exit 2
fi

RS=()
while IFS= read -r line; do RS+=("$line"); done \
  < <(git ls-files -z -- '*.rs' | tr '\0' '\n' | sed '/^$/d')
[ "${#RS[@]}" -gt 0 ] || { echo "error: examined zero tracked .rs files" >&2; exit 2; }

TMP=$(mktemp -d)
trap 'rm -rf "$TMP"' EXIT

# virtual rename map (old tracked path -> new path), newline-delimited TSV
: > "$TMP/map.tsv"
: > "$TMP/dir-map.tsv"
: > "$TMP/mod-moves.tsv"

# 1. module-directory renames: a kebab stem file with a same-named sibling directory
#    (install-groups.rs + install-groups/ -> install_groups.*). Only src/ module dirs;
#    integration-test fixture dirs (tests/codex-resume/) keep their names.
for f in "${RS[@]}"; do
  b=${f##*/}; case "$b" in *-*.rs) ;; *) continue ;; esac
  d=${f%/*}; stem=${b%.rs}
  case "$d" in */tests|*/tests/*) continue ;; esac
  [ -d "$d/$stem" ] || continue
  printf '%s\t%s\n' "$d/$stem" "$d/${stem//-/_}" >> "$TMP/dir-map.tsv"
done

# 2. mod-layout moves
if [ "$MOD_LAYOUT" -eq 1 ]; then
  while IFS= read -r m; do
    [ -n "$m" ] || continue
    printf '%s\t%s\n' "$m" "${m%/mod.rs}.rs" >> "$TMP/mod-moves.tsv"
  done < <(git ls-files -z -- '*mod.rs' | tr '\0' '\n')
fi

# collision checks
fail=0
while IFS=$'\t' read -r od nd; do
  [ -n "$od" ] || continue
  [ -e "$nd" ] && { echo "error: directory target exists: $nd" >&2; fail=1; }
done < "$TMP/dir-map.tsv"
while IFS=$'\t' read -r om nm; do
  [ -n "$om" ] || continue
  [ -e "$nm" ] && { echo "error: mod.rs sibling exists: $nm" >&2; fail=1; }
done < "$TMP/mod-moves.tsv"

# 3. file renames (basename only), after virtual dir renames
for f in "${RS[@]}"; do
  b=${f##*/}; case "$b" in *-*.rs) ;; *) continue ;; esac
  vd=${f%/*}
  while IFS=$'\t' read -r od nd; do
    [ -n "$od" ] || continue
    case "$vd" in "$od") vd=$nd ;; "$od"/*) vd=$nd/${vd#"$od"/} ;; esac
  done < "$TMP/dir-map.tsv"
  nf=$vd/${b//-/_}
  [ "$nf" = "$f" ] && continue
  printf '%s\t%s\n' "$f" "$nf" >> "$TMP/map.tsv"
done

# file collisions against tracked paths and other targets
if [ "$ATTRS_ONLY" -eq 1 ]; then
  : > "$TMP/map.tsv"; : > "$TMP/dir-map.tsv"; : > "$TMP/mod-moves.tsv"
else
  { git ls-files; cut -f2 "$TMP/map.tsv"; } | sort | uniq -d | grep -q . \
    && { echo "error: rename target collides with a tracked path:" >&2; \
         { git ls-files; cut -f2 "$TMP/map.tsv"; } | sort | uniq -d | sed 's/^/  /' >&2; fail=1; }
fi
[ "$fail" -eq 0 ] || exit 2

# attribute classification (one awk program over all .rs files)
awk -v MOVES_PLAN="$TMP/move-candidates.tsv" \
  -v DIRMAP="$TMP/dir-map.tsv" -v MMAP="$TMP/mod-moves.tsv" -v FMAP="$TMP/map.tsv" '
  function norm(p,   n,a,i,out,k) {
    n=split(p,a,"/"); k=0
    for (i=1;i<=n;i++) {
      if (a[i]=="" || a[i]==".") continue
      if (a[i]=="..") { if (k>0 && out[k]!="..") k--; else { k++; out[k]=".." } ; continue }
      k++; out[k]=a[i]
    }
    p=(substr(p,1,1)=="/")?"/":""
    for (i=1;i<=k;i++) p=p (i>1?"/":"") out[i]
    if (p=="" ) p="."
    return p
  }
  function dirname(p,   n,a,r,i){ n=split(p,a,"/"); if (n<=1) return "."; r=a[1]; for(i=2;i<n;i++) r=r"/"a[i]; return r }
  function basename(p,   n,a){ n=split(p,a,"/"); return a[n] }
  function map_path(p,   i,od,np,om,nm2,fp,fn2) {
    for (i=1;i<=nd;i++) {
      od=dmap[i,1]; np=dmap[i,2]
      if (p==od) p=np
      else if (index(p,od"/")==1) p=np substr(p,length(od)+1)
    }
    for (i=1;i<=nm;i++) if (p==mmap[i,1]) return mmap[i,2]
    for (i=1;i<=nf2;i++) if (p==fmap[i,1]) return fmap[i,2]
    return p
  }
  function is_root(f,   b){
    b=basename(f)
    if (b=="main.rs" || b=="lib.rs" || b=="build.rs") return 1
    # integration-test crate root: sits in a tests/ directory outside src/
    if (f ~ /(^|\/)tests\/[^\/]+\.rs$/ && f !~ /(^|\/)src\//) return 1
    return 0
  }
  function set_default_paths(af,ident,   d,b,stem){
    d=dirname(af); b=basename(af)
    # mod.rs is a directory root: its submodules resolve beside it, not in a stem dir.
    if (is_root(af) || b=="mod.rs") { DP1=norm(d"/"ident".rs"); DP2=norm(d"/"ident"/mod.rs"); return }
    stem=substr(b,1,length(b)-3)
    DP1=norm(d"/"stem"/"ident".rs"); DP2=norm(d"/"stem"/"ident"/mod.rs")
  }
  BEGIN{
    FS="\t"
    while ((getline line < DIRMAP) > 0) { split(line,a,"\t"); nd++; dmap[nd,1]=a[1]; dmap[nd,2]=a[2] }
    close(DIRMAP)
    while ((getline line < MMAP) > 0) { split(line,a,"\t"); nm++; mmap[nm,1]=a[1]; mmap[nm,2]=a[2] }
    close(MMAP)
    while ((getline line < FMAP) > 0) { split(line,a,"\t"); nf2++; fmap[nf2,1]=a[1]; fmap[nf2,2]=a[2] }
    close(FMAP)
    for (i=1;i<=nf2;i++){ fb=basename(fmap[i,1]); nb=basename(fmap[i,2]); bn2new[fb]=nb }
    FS=""
  }
  FNR==1 { file=FILENAME; vfile=map_path(file) }
  /^[[:space:]]*#\[path[[:space:]]*=/ {
    raw=$0; ln=FNR
    getline nxt
    # allow further stacked attributes between #[path] and the mod item
    while (nxt ~ /^[[:space:]]*#\[/) { getline nxt }
    if (match(nxt, /^[[:space:]]*(pub([[:space:]]*\(crate\))?[[:space:]]+)?mod[[:space:]]+[A-Za-z_][A-Za-z0-9_]*[[:space:]]*;/)) {
      s=nxt; sub(/^[[:space:]]*((pub([[:space:]]*\(crate\))?)[[:space:]]+)?mod[[:space:]]+/,"",s); sub(/[[:space:]]*;.*$/,"",s)
      ident=s
      lit=raw; sub(/^[^"]*"/,"",lit); sub(/"[[:space:]]*\][[:space:]]*$/,"",lit)
      # map the literal through basename renames
      nlit=lit
      for (k in bn2new) {
        token=k; repl=bn2new[k]
        out=""; rest=nlit
        while ((p=index(rest,token))>0) { out=out substr(rest,1,p-1) repl; rest=substr(rest,p+length(token)) }
        nlit=out rest
      }
      # map kebab directory segments with planned dir renames
      for (i=1;i<=nd;i++) {
        seg=basename(dmap[i,1]); rep=basename(dmap[i,2])
        if (index("/" nlit "/", "/" seg "/")) {
          out=""; rest=nlit
          while ((p=index(rest,seg))>0) { out=out substr(rest,1,p-1) rep; rest=substr(rest,p+length(seg)) }
          nlit=out rest
        }
      }
      vdir=dirname(vfile)
      res=norm(vdir"/"lit); nres=norm(vdir"/"nlit)
      set_default_paths(vfile,ident)
      action="keep"; det=""
      if (res==DP1 || res==DP2) { action="delete"; det="redundant" }
      else if (nlit!=lit) {
        if (nres==DP1 || nres==DP2) { action="delete"; det="redundant" }
        else { action="rewrite"; det=nlit }
      }
      # Move a misplaced companion into the host module own default directory and drop the
      # attr: a renamed sibling a non-root host loads by bare basename (the file moves into
      # the host stem dir; the module path is set by the declaration site, not the file
      # location), or an already-snake *_tests.rs companion. A tests/mod.rs target is left
      # for --mod-layout; subdirectory/parent-dir literals stay (structural #[path]).
      if (action=="rewrite" && basename(nres)!="mod.rs" && nlit !~ /[\/]/ && nlit !~ /\.\./ &&
          index(nres,vdir"/")==1) {
        print "CHECKMOVE\t" vfile "\t" ln "\t" ident "\t" map_path(nres) "\t" DP1 > MOVES_PLAN
      } else if (action=="keep" && basename(nres)!="mod.rs" &&
          !is_root(vfile) && nlit !~ /[\/]/ && nlit !~ /\.\./ &&
          (ident=="tests" || basename(nres) ~ /_tests\.rs$/) && index(nres,vdir"/")==1) {
        print "CHECKMOVE\t" vfile "\t" ln "\t" ident "\t" map_path(nres) "\t" DP1 > MOVES_PLAN
      }
      if (action!="keep") print action "\t" vfile "\t" ln "\t" ident "\t" det
    }
  }
' "${RS[@]}" \
  | sort -u > "$TMP/attrs.tsv"
touch "$TMP/move-candidates.tsv"
[ "$ATTRS_ONLY" -eq 1 ] && : > "$TMP/move-candidates.tsv"

# Keep only CHECKMOVE candidates whose target is free and whose source exists today
# (the source may still sit under its pre-rename kebab name).
: > "$TMP/moves.tsv"
: > "$TMP/reverse-map.tsv"
: > "$TMP/moved-targets"
while IFS=$'\t' read -r old new; do printf '%s\t%s\n' "$new" "$old"; done < "$TMP/map.tsv" > "$TMP/reverse-map.tsv"
while IFS=$'\t' read -r tag af ln ident from to; do
  [ "$tag" = CHECKMOVE ] || continue
  cur=$from
  [ -e "$cur" ] || cur=$(awk -F'\t' -v k="$from" '$1==k{print $2; exit}' "$TMP/reverse-map.tsv")
  [ -n "$cur" ] || continue
  # The moved companion must have exactly one host: its own basename appears in one
  # tracked .rs file. Shared helpers (referenced from many tests) stay put.
  refs=$(git grep -F -l -e "$(basename "$cur")" -- '*.rs' 2>/dev/null | wc -l | tr -d ' ')
  if [ -e "$cur" ] && [ ! -e "$to" ] && ! grep -Fxq "$to" "$TMP/moved-targets" && [ "$refs" = "1" ]; then
    printf '%s\t%s\t%s\t%s\t%s\n' "$af" "$ln" "$ident" "$from" "$to" >> "$TMP/moves.tsv"
    printf '%s\n' "$to" >> "$TMP/moved-targets"
  fi
done < "$TMP/move-candidates.tsv"

# text-token rewrite targets (whole basename tokens, tracked text, no changelogs/lockfiles)
: > "$TMP/text-files"
if [ -s "$TMP/map.tsv" ]; then
  args=(); while IFS=$'\t' read -r old new; do args+=(-e "${old##*/}"); done < "$TMP/map.tsv"
  git grep -l -z "${args[@]}" -- . 2>/dev/null | tr '\0' '\n' \
    | grep -Ev '(^|/)CHANGELOG\.md$|(^|/)Cargo\.lock$' | sort -u > "$TMP/text-files" || true
fi

# plan
: > "$TMP/plan.txt"
while IFS=$'\t' read -r od nd; do [ -n "$od" ] && echo "DIR-RENAME	$od	$nd"; done < "$TMP/dir-map.tsv" >> "$TMP/plan.txt"
while IFS=$'\t' read -r om nm; do [ -n "$om" ] && echo "MOVE	$om	$nm"; done < "$TMP/mod-moves.tsv" >> "$TMP/plan.txt"
while IFS=$'\t' read -r old new; do echo "RENAME	$old	$new"; done < "$TMP/map.tsv" >> "$TMP/plan.txt"
awk -F'\t' '$1=="delete"{print "ATTR-DELETE\t"$2":"$3"\t"} $1=="rewrite"{print "ATTR-REWRITE\t"$2":"$3"\t-> "$5}' "$TMP/attrs.tsv" >> "$TMP/plan.txt"
while IFS=$'\t' read -r af ln ident from to; do echo "FILE-MOVE	$from	$to (+drop attr $af:$ln)"; done < "$TMP/moves.tsv" >> "$TMP/plan.txt"
while read -r tf; do [ -n "$tf" ] && echo "TEXT-REWRITE	$tf"; done < "$TMP/text-files" >> "$TMP/plan.txt"
sort -o "$TMP/plan.txt" "$TMP/plan.txt"

if [ ! -s "$TMP/plan.txt" ]; then
  echo "No work; tree is already aligned (${#RS[@]} .rs files examined)."
  exit 0
fi

n=$(wc -l < "$TMP/plan.txt" | tr -d ' ')
echo "Plan for $REPO — $n actions (dry run; --apply to perform):"
awk -F'\t' '{printf "  %-13s %s %s\n",$1,$2,$3}' "$TMP/plan.txt"
[ "$APPLY" -eq 1 ] || exit 0

# apply
while IFS=$'\t' read -r od nd; do [ -n "$od" ] && git mv "$od" "$nd"; done < "$TMP/dir-map.tsv"
while IFS=$'\t' read -r om nm; do [ -n "$om" ] || continue
  mkdir -p "$(dirname "$nm")"; git mv "$om" "$nm"; done < "$TMP/mod-moves.tsv"
while IFS=$'\t' read -r old new; do git mv "$old" "$new"; done < "$TMP/map.tsv"
while IFS=$'\t' read -r af ln ident from to; do
  [ -n "$from" ] || continue
  # `from` is in post-file-rename virtual names
  mkdir -p "$(dirname "$to")"; git mv "$from" "$to"
done < "$TMP/moves.tsv"

# attribute edits per physical file
awk -F'\t' '{print $2}' "$TMP/attrs.tsv" | sort -u > "$TMP/attr-files"
# moves delete their attr too; attrs.tsv listed them rewrite/keep, so build the delete set from moves
while IFS=$'\t' read -r af ln ident from to; do printf '%s\t%s\n' "$af" "$ln"; done < "$TMP/moves.tsv" > "$TMP/move-attr-lines"

while read -r vf; do
  [ -n "$vf" ] || continue
  awk -F'\t' -v VF="$vf" -v ATTRS="$TMP/attrs.tsv" -v MOVEL="$TMP/move-attr-lines" '
    BEGIN{
      while ((getline l < ATTRS)>0) { split(l,a,"\t"); if(a[2]==VF){ if(a[1]=="delete") del[a[3]]=1; else if(a[1]=="rewrite") lit[a[3]]=a[5] } }
      while ((getline ml < MOVEL)>0) { split(ml,a,"\t"); if(a[1]==VF) del[a[2]]=1 }
    }
    {
      if (FNR in del) next
      if (FNR in lit) { match($0,/"[^"]*"/); $0=substr($0,1,RSTART-1) "\"" lit[FNR] "\"" substr($0,RSTART+RLENGTH) }
      print
    }
  ' "$vf" > "$TMP/edited"
  mv "$TMP/edited" "$vf"
done < "$TMP/attr-files"
# files whose only attr action came from a move (not in attrs.tsv) still need editing
while IFS=$'\t' read -r af ln ident from to; do
  grep -Fqx "$af" "$TMP/attr-files" || printf '%s\n' "$af"
done < "$TMP/moves.tsv" | sort -u > "$TMP/move-only-files"
while read -r vf; do
  [ -n "$vf" ] || continue
  awk -F'\t' -v VF="$vf" -v MOVEL="$TMP/move-attr-lines" '
    BEGIN{ while ((getline ml < MOVEL)>0){ split(ml,a,"\t"); if(a[1]==VF) del[a[2]]=1 } }
    { if (FNR in del) next; print }
  ' "$vf" > "$TMP/edited"
  mv "$TMP/edited" "$vf"
done < "$TMP/move-only-files"

# text rewrites (literal, whole-occurrence replacement) at post-rename physical paths
if [ -s "$TMP/text-files" ]; then
  while read -r tf; do
    [ -n "$tf" ] || continue
    phys=$(awk -F'\t' -v k="$tf" '$1==k{print $2;exit}' "$TMP/map.tsv")
    [ -n "$phys" ] || phys=$tf
    [ -f "$phys" ] || { echo "error: rewrite target vanished: $tf ($phys)" >&2; exit 1; }
    awk -v MAP="$TMP/map.tsv" '
      BEGIN{ while((getline l<MAP)>0){ split(l,a,"\t"); pairs[basename(a[1])]=basename(a[2]) } }
      function basename(p,   n,x){ n=split(p,x,"/"); return x[n] }
      function litrep(s,k,r,   p,out,rest){ out=""; rest=s
        while((p=index(rest,k))>0){ out=out substr(rest,1,p-1) r; rest=substr(rest,p+length(k)) }
        return out rest }
      { line=$0; for(k in pairs) line=litrep(line,k,pairs[k]); print line }
    ' "$phys" > "$TMP/t" && mv "$TMP/t" "$phys"
  done < "$TMP/text-files"
fi

echo "Applied $n actions. Review with git status and run the repository gates."
