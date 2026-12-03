#!/usr/bin/env bash
# Deterministic checks of the repository rules.
# It reads git objects only. It does not check out and does not run code from <head>.
# Use: ci/guard.sh <base> <head>        Example: ci/guard.sh origin/main HEAD
set -euo pipefail
export LC_ALL=C # The result must not depend on the locale of the computer.

MAX_DOC_LINES=200  # each document
# The lines of code in src/. An empty line and a line that is only a `//` comment do not count:
# a comment that says why is free. The owner gives a new limit when a stage starts.
MAX_SRC_LINES=1100
# A change to a protected path changes the rules. It must be alone in its pull request.
PROTECTED='^(SPEC\.md|CLAUDE\.md|LICENSE|Cargo\.toml|Cargo\.lock|rust-toolchain\.toml|\.cargo/|\.github/|ci/)|(^|/)(\.gitattributes|\.gitmodules|\.?clippy\.toml|\.?rustfmt\.toml)$'

base="$(git merge-base "$1" "$2")"
head="$(git rev-parse --verify "$2^{commit}")"
fail=0
bad() { echo "FAIL: $*"; fail=1; }
lines() { echo $(($(git cat-file blob "$head:$1" | wc -l))); }
code() { git cat-file blob "$head:$1" | awk '!/^[ \t\r]*(\/\/.*)?$/ {n++} END {print n + 0}'; }
tests() { { git grep -c -F '#[test]' "$1" -- '*.rs' || true; } | awk -F: '{n += $NF} END {print n + 0}'; }

# 1. Path names are plain. Thus the checks below can read one path on each line.
# 2. Each document is short. 3. The source stays in its budget.
src=0
while IFS= read -r -d '' path; do
  [[ "$path" =~ ^[A-Za-z0-9._/-]+$ ]] || bad "A path name has a character that is not permitted: $(printf '%q' "$path")"
  case "$path" in
    *.md | *.txt)
      n="$(lines "$path")"
      [ "$n" -le "$MAX_DOC_LINES" ] || bad "$path has $n lines. The limit is $MAX_DOC_LINES."
      ;;
    src/*.rs) src=$((src + $(code "$path"))) ;;
  esac
done < <(git ls-tree -r -z --name-only "$head")
[ "$src" -le "$MAX_SRC_LINES" ] || bad "src/ has $src lines of code. The limit is $MAX_SRC_LINES."

# 4. No symbolic link and no submodule: each path is a file with its own content.
if git ls-tree -r "$head" | grep -E '^(120000|160000) '; then
  bad "A symbolic link or a submodule is in the tree."
fi

# 5. Tests are append-only: the number does not go down, and no test is ignored.
was="$(tests "$base")"
now="$(tests "$head")"
[ "$now" -ge "$was" ] || bad "The number of tests went down: $was to $now."
if git grep -n -F '#[ignore' "$head" -- '*.rs'; then
  bad "A test is ignored."
fi

# 6. A change of the rules is alone. Thus a rule change cannot hide in a code change.
changed="$(git diff --name-only --no-renames "$base" "$head")"
protected="$(grep -E "$PROTECTED" <<<"$changed" || true)"
other="$(grep -Ev "$PROTECTED" <<<"$changed" || true)"
if [ -n "$protected" ]; then
  echo "PROTECTED paths in this change. The owner must read each one:"
  sed 's/^/  /' <<<"$protected"
  [ -z "$other" ] || bad "Protected paths and other paths are in one change. Divide it."
fi

if [ "$fail" -ne 0 ]; then
  echo "guard: FAIL"
  exit 1
fi
echo "guard: PASS ($src of $MAX_SRC_LINES lines of code, $now tests)"
