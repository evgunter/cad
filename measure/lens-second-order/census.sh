#!/bin/bash
# usage: census.sh <worktree> <target> <outfile> [TMP_MUT]
set -u
cd "$1"
export CARGO_TARGET_DIR="$2"
L=/tmp/claude-0/s/862580387095/scratchpad/lens
EXPR=$(sed 's/.*/test(=&)/' $L/census-tests.txt | paste -sd'|')
cargo nextest run -p sweep --test all --no-fail-fast --no-capture -E "$EXPR" > "$3.build" 2>&1 &
wait
echo "EXIT $?" >> "$3.build"
grep -E '^(TMPGATE|TMPARM|TMPLENS)' "$3.build" > "$3"
echo DONE >> "$3"
