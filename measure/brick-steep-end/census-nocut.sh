#!/bin/bash
set -u
S=/tmp/claude-0/s/074949453387/scratchpad
WT=/home/user/bsteep-wt
export CARGO_TARGET_DIR=/home/user/bsteep-census-target CARGO_PROFILE_DEV_OPT_LEVEL=1 CARGO_PROFILE_TEST_OPT_LEVEL=1 TMP_GATE=1
EXPR=$(sed 's/.*/test(=&)/' $S/bsteep-census-tests.txt | paste -sd'|')
cd $WT
git checkout -q -f --detach f6f1dd25ae6df8977a4cbdf9e478ea8f789b8689
git apply $S/bsteep-harness-main.patch || { echo "APPLY FAIL nocut" >> $S/bsteep-census.progress; exit 1; }
sed -i 's/Axes::Metric => cut_at(cell, root, axis_v),/Axes::Metric => { let _ = cut_at(cell, root, axis_v); geom::mid_param(lo, hi) }/' crates/topo/src/clearance.rs
grep -q 'let _ = cut_at' crates/topo/src/clearance.rs || { echo "SED FAIL nocut" >> $S/bsteep-census.progress; exit 1; }
date -u +"%H:%M start nocut" >> $S/bsteep-census.progress
cargo nextest run -p sweep --test all --no-fail-fast --no-capture -E "$EXPR" > $S/bsteep-census-nocut.build 2>&1
echo "EXIT $?" >> $S/bsteep-census-nocut.build
grep -E "^TMPGATE" $S/bsteep-census-nocut.build > $S/bsteep-census-nocut.txt
git checkout -q -f --detach f6f1dd25ae6df8977a4cbdf9e478ea8f789b8689
date -u +"%H:%M done nocut" >> $S/bsteep-census.progress
echo NOCUTDONE >> $S/bsteep-census.progress
