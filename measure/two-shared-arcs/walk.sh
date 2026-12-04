#!/bin/bash
# usage: walk.sh <worktree> <target> <out>
cd "$1/demos/tour"
start=$(date +%s)
CARGO_TARGET_DIR="$2" cargo run --release --example embed_walk > "$3.raw" 2> "$3.err"
echo "EXIT $? WALL $(( $(date +%s) - start ))" >> "$3.err"
grep '^WALK' "$3.raw" > "$3"
echo DONE >> "$3"
