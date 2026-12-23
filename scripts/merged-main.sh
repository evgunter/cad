#!/usr/bin/env bash
# merged-main.sh BASE MAIN — what HEAD brings in from MAIN over its base BASE,
# as `name=value` lines for $GITHUB_OUTPUT, each value a list of shas:
#
#   carried      MAIN's tip and HEAD's merge bases with it
#                (check-fast-set-times.py, "WHAT A MERGE CARRIES IN")
#   merged_main  those merge bases BASE lacks: the main this change merges in.
#                Not MAIN's tip, whose newer work is not in this tree
#   fork         the merge bases of BASE and merged_main: where they parted
#
# The last two are what the gates' ratchets read (scripts/gates/lib.sh, "WHAT A
# RATCHET COMPARES WITH"), and are empty where BASE is MAIN's tip. Needs the
# history; `--selftest` runs it on a small one.
set -euo pipefail

# `git merge-base --all`, where no common commit is an empty answer.
merge_bases() { git merge-base --all "$@" || [ "$?" = 1 ]; }

merged_main() {
  local base=$1 main=$2 ref bases fork=""
  local -a merged=()
  bases=$(merge_bases HEAD "$main")
  for ref in $bases; do
    git merge-base --is-ancestor "$ref" "$base" || merged+=("$ref")
  done
  # Of several, git takes the fork from their merge.
  [ "${#merged[@]}" = 0 ] || fork=$(merge_bases "$base" "${merged[@]}")
  # shellcheck disable=SC2086 # lists of shas
  {
    echo carried= $({ git rev-parse "$main"; printf '%s\n' $bases; } | sort -u)
    echo merged_main= "${merged[@]}"
    echo fork= $fork
  } | sed 's/= /=/'
}

selftest() {
  tmp=$(mktemp -d)
  trap 'rm -rf "$tmp"' EXIT
  git init -q "$tmp"
  cd "$tmp"
  local tree
  tree=$(git write-tree)
  # commit NAME PARENT... — an empty commit, tagged NAME.
  commit() {
    local name=$1 parent
    local -a parents=()
    shift
    for parent in "$@"; do parents+=(-p "$parent"); done
    git tag "$name" "$(git -c user.name=t -c user.email=t@localhost commit-tree -m "$name" ${parents[@]+"${parents[@]}"} "$tree")"
  }
  # expect WHAT HEAD BASE MAIN CARRIED MERGED FORK — the lists, as tag names.
  expect() {
    git checkout -q --detach "$2"
    local got want
    got=$(merged_main "$3" "$4" | while IFS='=' read -r name shas; do
      # shellcheck disable=SC2086 # a list of shas
      echo "$name=$([ -z "$shas" ] || git describe --tags --exact-match $shas | sort | paste -sd ' ')"
    done)
    want=$(printf 'carried=%s\nmerged_main=%s\nfork=%s' "$5" "$6" "$7")
    if [ "$got" != "$want" ]; then
      printf 'merged-main selftest FAILED: %s\n%s\nnot\n%s\n' "$1" "$got" "$want" >&2
      exit 1
    fi
  }
  commit m1
  commit m2 m1
  commit m3 m2
  commit b1 m1
  commit lane b1 m2
  commit merge b1 lane
  expect "a branch takes main, which has moved on" merge b1 m3 "m2 m3" "m2" "m1"
  commit work b1
  expect "a branch that merges no main" work b1 m3 "m1 m3" "" ""
  commit pr m2
  commit prmerge m2 pr
  expect "a PR to main, which has moved on" prmerge m2 m3 "m2 m3" "" ""
  # Main merged b1 and the branch merged m2: two forks.
  commit m4 m3 b1
  commit b2 b1 m2
  commit cross b2 m4
  expect "a branch and main that each merged the other" cross b2 m4 "m4" "m4" "b1 m2"
  # HEAD takes two lines of main that main has since merged.
  commit s1 b1
  commit m5 m3 s1
  commit two b2 m3 s1
  expect "two merged commits, each with a fork of its own" two b2 m5 "m3 m5 s1" "m3 s1" "b1 m2"
  commit alone
  commit unrelated alone m2
  expect "no fork" unrelated alone m3 "m2 m3" "m2" ""
  echo "merged-main selftest OK: a main merge, no main merged, a PR to main, a criss-cross, two merged commits, no fork"
}

case "$#:${1:-}" in
  1:--selftest) selftest ;;
  2:*) merged_main "$@" ;;
  *) printf 'usage: %s BASE MAIN | --selftest\n' "$0" >&2; exit 2 ;;
esac
