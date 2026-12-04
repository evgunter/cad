#!/bin/bash
# usage: census.sh <worktree> <target> <outfile>   (TMP_GATE=1 in env)
set -u
cd "$1"
export CARGO_TARGET_DIR="$2"
L="$1/measure/confirm-reads-sides"
EXPR=$(sed 's/.*/test(=&)/' $L/census-tests.txt | paste -sd'|')
cargo nextest run -p sweep --test all --no-fail-fast -j 2 --no-capture -E "$EXPR" > "$3.build" 2>&1
echo "EXIT $?" >> "$3.build"
grep -E '^(TMPGATE|TMPSIDES)|^\s+(PASS|FAIL)' "$3.build" > "$3"
echo DONE >> "$3"
