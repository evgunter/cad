#!/bin/bash
# usage: census.sh <worktree> <target> <outfile>
set -u
cd "$1"
export CARGO_TARGET_DIR="$2"
EXPR=$(sed 's/.*/test(=&)/' /home/user/pp-scratch/census-tests.txt | paste -sd'|')
TMP_GATE=1 cargo nextest run -p sweep --test all --no-fail-fast --no-capture -E "$EXPR" > "$3.build" 2>&1
echo "EXIT $?" >> "$3.build"
grep -E "^TMPGATE" "$3.build" > "$3"
echo DONE >> "$3"
