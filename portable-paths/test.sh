#!/usr/bin/env bash
# Fixture tests for portable-paths/check.sh: proves clean code passes, hardcoded macOS/Linux/Windows
# user home paths fail, and opt-out / generated exemptions behave as documented.
set -euo pipefail

script_dir=$(cd "$(dirname "$0")" && pwd)
checker="$script_dir/check.sh"

tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT

make_repo() {
  local dir="$1"
  mkdir -p "$dir"
  git -C "$dir" init -q
  git -C "$dir" config user.email test@example.com
  git -C "$dir" config user.name test
}

# 1. Clean relative path script passes.
make_repo "$tmp/clean"
mkdir -p "$tmp/clean/scripts"
cat > "$tmp/clean/scripts/gen.py" <<'PY'
import pathlib
REPO_ROOT = pathlib.Path(__file__).resolve().parent.parent
OUT = REPO_ROOT / "public/assets"
PY
(cd "$tmp/clean" && "$checker") >/dev/null

# 2. Hardcoded macOS /Users/... path fails.
make_repo "$tmp/bad-mac"
mkdir -p "$tmp/bad-mac/scripts"
printf 'OUT = "/Users/alice/worktrees/demo/out"\n' > "$tmp/bad-mac/scripts/gen.py" # portable-paths:allow
if (cd "$tmp/bad-mac" && "$checker") >/dev/null 2>&1; then
  echo "portable-paths/test.sh: accepted hardcoded /Users/ path" >&2
  exit 1
fi

# 3. Hardcoded Linux /home/... path fails.
make_repo "$tmp/bad-linux"
printf 'const p = "/home/bob/repo/data.json";\n' > "$tmp/bad-linux/index.ts" # portable-paths:allow
if (cd "$tmp/bad-linux" && "$checker") >/dev/null 2>&1; then
  echo "portable-paths/test.sh: accepted hardcoded /home/ path" >&2
  exit 1
fi

# 4. Hardcoded Windows C:\Users\... path fails.
make_repo "$tmp/bad-win"
printf 'let p = r"C:\\Users\\carol\\repo\\out";\n' > "$tmp/bad-win/main.rs" # portable-paths:allow
if (cd "$tmp/bad-win" && "$checker") >/dev/null 2>&1; then
  echo "portable-paths/test.sh: accepted hardcoded C:\\Users\\ path" >&2
  exit 1
fi

# 5. Explicit portable-paths:allow passes.
make_repo "$tmp/allowed"
printf 'const sample = "/Users/alice/.config/demo"; // portable-paths:allow\n' > "$tmp/allowed/test.ts"
(cd "$tmp/allowed" && "$checker") >/dev/null

# 6. Generated file exemption passes.
make_repo "$tmp/generated"
printf '// Generated file. Do not edit.\nexport const x = "/Users/alice/x";\n' > "$tmp/generated/out.ts" # portable-paths:allow
(cd "$tmp/generated" && "$checker") >/dev/null

echo "portable-paths/test.sh: all 6 fixture cases passed"
