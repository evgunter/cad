#!/bin/bash
# usage: qb.sh <bin> <tree> <label> <filter> [timeout]
cd $2/crates/editor-core
export RUST_MIN_STACK=268435456
out=/home/user/runs/$3.log
start=$(date +%s)
timeout ${5:-1500} $1 "$4" --nocapture --test-threads=1 > $out 2>&1
echo "EXIT $? secs $(( $(date +%s) - start ))" >> $out
