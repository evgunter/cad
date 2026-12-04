#!/bin/bash
# usage: census.sh <worktree> <target> <outfile>
set -u
cd "$1"
export CARGO_TARGET_DIR="$2"
L=/tmp/claude-0/s/472019226777/scratchpad/tsa
EXPR=$(sed 's/.*/test(=&)/' $L/census-tests.txt | paste -sd'|')
start=$(date +%s)
TMP_GATE=1 cargo nextest run -p sweep --test all --no-fail-fast --no-capture -E "$EXPR" > "$3.build" 2>&1
echo "EXIT $? WALL $(( $(date +%s) - start ))" >> "$3.build"
grep -E '^(TMPGATE|TMPARM)' "$3.build" > "$3"
echo DONE >> "$3"
