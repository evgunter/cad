#!/bin/bash
# usage: census.sh <worktree> <target> <outfile>   (env passes TMP_* through)
set -u
cd "$1"
export CARGO_TARGET_DIR="$2"
L="$1/measure/closed-curve-vertex-alone"
EXPR=$(sed 's/.*/test(=&)/' $L/census-tests.txt | paste -sd'|')
cargo nextest run -p sweep --test all --no-fail-fast --no-capture -E "$EXPR" > "$3.build" 2>&1
echo "EXIT $?" >> "$3.build"
grep -E "^(TMPGATE|TMPP2|TMPOUT|TMPTIEDARM)" "$3.build" > "$3"
echo DONE >> "$3"
