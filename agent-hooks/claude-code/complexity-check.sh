#!/usr/bin/env bash
# Claude Code hook: run AutoRatchet on what Claude changed.
#   complexity-check.sh start    UserPromptSubmit: note the last commit, to tell Claude's commits from a person's.
#   complexity-check.sh edited   PostToolUse (Edit|Write|MultiEdit): the one file just changed, against the last
#                                commit, in about a second.
#   complexity-check.sh stop     Stop: every source file the branch changed, committed or not, against where it
#                                left the default branch, once per turn, before Claude hands back.
# Silent when clean. On problems: exit 2 with the report on stderr, which Claude reads and acts on.
# Blocks on what CI would fail (a function over its limit that got worse, a new function over a limit,
# a function that crossed a limit, a file that cannot be measured) and on any new complexity override
# comment: a new override approves a score, and an agent may not approve its own. A person commits those.
# Needs: jq, git, and AutoRatchet (node_modules/.bin/autoratchet, or autoratchet on PATH).
set -uo pipefail

mode=${1:-edited}
input=$(cat)
cd "${CLAUDE_PROJECT_DIR:-.}" || exit 0
# The project's npm install, else an autoratchet on PATH (Rust projects install the binary).
ratchet=${AUTORATCHET:-node_modules/.bin/autoratchet}
[ -x "$ratchet" ] || ratchet=$(command -v autoratchet) || exit 0
git rev-parse --verify -q HEAD >/dev/null || exit 0 # no commit to compare with yet

# The commit each session's turn started from.
session=$(printf '%s' "$input" | jq -r '.session_id // empty' | tr -cd 'A-Za-z0-9-')
turns=$(git rev-parse --git-path autoratchet-turns)
if [ "$mode" = "start" ]; then
  mkdir -p "$turns" && find "$turns" -type f -mtime +7 -delete
  [ -n "$session" ] && git rev-parse HEAD >"$turns/$session"
  exit 0
fi

is_source() {
  # Default scope skips build output and dependencies. With AUTORATCHET_PATHS set, its pathspecs
  # decide instead, as `path` does in CI: selecting src/generated must check src/generated.
  if [ -z "${AUTORATCHET_PATHS:-}" ]; then
    case "$1" in
      node_modules/* | dist/* | build/* | coverage/* | target/* | */target/* | vendor/* | */vendor/* | .venv/* | venv/* | */generated/*) return 1 ;;
    esac
  fi
  case "$1" in
    *.d.ts) return 1 ;;
    *.ts | *.tsx | *.js | *.jsx | *.mts | *.cts | *.mjs | *.cjs | *.rs | *.py | *.go) return 0 ;;
    *) return 1 ;;
  esac
}

# The commit where HEAD left the default branch, as CI compares with; the last commit if there is none.
merge_base() {
  for branch in origin/HEAD origin/main origin/master main master; do
    git rev-parse --verify -q "$branch^{commit}" >/dev/null || continue
    git merge-base "$branch" HEAD && return
    break
  done
  git rev-parse HEAD
}

# Uncommitted files. NUL-separated, so paths come raw: without -z git quotes non-ASCII names ("caf\303\251.go").
# Each entry is "XY path"; a rename or copy (R or C in either column) is followed by its old path, skipped.
uncommitted() {
  git status --porcelain -z --untracked-files=all | while IFS= read -r -d '' entry; do
    case "${entry:0:2}" in *R* | *C*) IFS= read -r -d '' _ ;; esac # either column: staged or not
    printf '%s\0' "${entry:3}"
  done
}

base=HEAD
files=()
if [ "$mode" = "stop" ]; then
  # A problem Claude could not fix must not trap it in a loop: report, don't block twice.
  active=$(printf '%s' "$input" | jq -r '.stop_hook_active // false')
  # What the branch has committed counts too.
  base=$(merge_base)
  while IFS= read -r -d '' f; do
    [ -f "$f" ] && is_source "$f" && files+=("$f")
  done < <({ git diff --name-only -z "$base" HEAD; uncommitted; } | LC_ALL=C sort -zu)
else
  active=false
  f=$(printf '%s' "$input" | jq -r '.tool_input.file_path // .tool_response.filePath // empty')
  f=${f#"$PWD"/}
  [ -n "$f" ] && [ -f "$f" ] && is_source "$f" && files+=("$f")
fi
[ ${#files[@]} -gt 0 ] || exit 0

# AUTORATCHET_PATHS holds the workflow's `path` pathspecs: keep only the changed files CI would check.
# They filter the list here; passed to check they would be added to it (git pathspecs are a union).
if [ -n "${AUTORATCHET_PATHS:-}" ]; then
  kept=()
  set -f # pathspecs, not shell globs
  # Both lists are unique (--deduplicate: git lists an unmerged path once per stage), so after one
  # sort a changed file CI also checks appears twice in a row.
  # NUL-separated raw paths throughout; linear after the sort, however many files the paths select.
  prev=""
  # shellcheck disable=SC2086 # split on purpose, e.g. "src :!src/generated"
  while IFS= read -r -d '' f; do
    [ "$f" = "$prev" ] && kept+=("$f")
    prev=$f
  done < <({ printf '%s\0' "${files[@]}"; git ls-files -z --deduplicate --cached --others --exclude-standard -- ${AUTORATCHET_PATHS}; } | LC_ALL=C sort -z)
  set +f
  files=(${kept[@]+"${kept[@]}"})
  [ ${#files[@]} -gt 0 ] || exit 0
fi

# :(literal): these are file names, not patterns; src/[id].go must not also match src/i.go.
check() {
  # shellcheck disable=SC2086 # split on purpose, e.g. "--threshold 12 --cognitive-threshold 18"
  "$ratchet" check --base "$1" ${AUTORATCHET_ARGS:-} -- "${files[@]/#/:(literal)}" 2>&1
}
new_overrides='Approved by a new override|sit on no single function'
report=$(check "$base")
status=$?
# 1 = regression, 3 = something could not be measured (often a file that does not parse yet).
# Both go back to Claude. 2 and 4 mean the tool itself failed: say so, but never block on it.
if [ "$status" -ne 0 ] && [ "$status" -ne 1 ] && [ "$status" -ne 3 ]; then
  printf "autoratchet failed (exit %s), skipping the check:\n%s\n" "$status" "$report" >&2
  exit 0
fi

problems=""
[ "$status" -eq 3 ] && problems+="$report\n\nMake every changed file parse, then the check can measure it.\n"
[ "$status" -eq 1 ] && problems+="$report\n\nFix the code, not the score: guard clauses, a lookup table, a switch over a union (a match over an enum in Rust), named predicates, or a decision table. Do not split a function at an arbitrary point.\n"
# A person may have committed the branch's overrides. Those added since this turn started, committed or not,
# are Claude's to remove; without a `start` hook, only the uncommitted ones are.
if [ "$base" != HEAD ] && printf '%s' "$report" | grep -qE "$new_overrides"; then
  turn=$(cat "$turns/$session" 2>/dev/null)
  git cat-file -e "$turn^{commit}" 2>/dev/null || turn=HEAD
  report=$(check "$turn")
fi
if printf '%s' "$report" | grep -qE "$new_overrides"; then
  # One comment can cover both metrics: list it once.
  overrides=$(printf '%s' "$report" | grep -E '^\s+line [0-9]+: |^  [^ ].*:[0-9]+  ' | awk '!seen[$0]++')
  problems+="New complexity override comments:\n$overrides\nRemove them. If you believe a score is a false positive, stop and ask the user; a person commits overrides.\n"
fi

[ -z "$problems" ] && exit 0
if [ "$active" = "true" ]; then
  printf "Complexity check still failing after a fix attempt (not blocking again):\n%b" "$problems" >&2
  exit 0
fi
printf "Complexity check failed:\n%b" "$problems" >&2
exit 2
