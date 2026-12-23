#!/bin/bash
# usage: q.sh <bin> <label> <mutant> <case> <filter> [timeout]
cd /home/user/rev9980-b/crates/editor-core
export RUST_MIN_STACK=268435456
bin=$1; label=$2; m=$3; c=$4; filter=$5; to=${6:-1500}
out=/home/user/runs/$label.m$m.$c.log
start=$(date +%s)
REV9980=$m REV9980_CASE=$c timeout $to $bin "$filter" --nocapture --test-threads=1 > $out 2>&1
echo "EXIT $? secs $(( $(date +%s) - start ))" >> $out
