#!/bin/bash
# run.sh <label> [filter] : build the probe target in the worktree and run it; output to out/<label>.txt
S=/tmp/claude-0/s/036296655378/scratchpad
cd $S/wt
export CARGO_TARGET_DIR=$S/target CARGO_BUILD_JOBS=3
mkdir -p $S/out
label=$1; filter=${2:-}
cargo test -p sweep --test review_thin_slab --no-run > $S/out/$label.build 2>&1 || { echo BUILD-FAILED >> $S/out/$label.build; exit 1; }
bin=$(ls -t $S/target/debug/deps/review_thin_slab-* | grep -v '\.d$' | head -1)
start=$(date +%s)
$bin $filter --nocapture --test-threads=4 > $S/out/$label.txt 2>&1
echo "exit=$? secs=$(( $(date +%s) - start )) eps=${CAD_TOLERANCE_EPS:-default}" >> $S/out/$label.txt
