#!/bin/bash
# serial mutant runs in the mut worktree: name, then nextest args
W=~/.local/share/cad-work/review-9222
cd $W/mut
run() { m=$1; shift; git checkout -q -- crates && python3 $W/mutant.py $m && cargo nextest run --no-fail-fast "$@" > $W/mut-$m.log 2>&1; echo "$m exit=$? $(grep -E 'Summary' $W/mut-$m.log)"; grep -E '^\s+FAIL' $W/mut-$m.log | sort -u | head -8; grep -E '^error(\[|:)' -A6 $W/mut-$m.log | head -12; }
for m in M3 M4 X1 X5 X7; do run $m -p geom-brep --lib -E 'test(/chart_singularity/)'; done
run X8 -p geom --lib -E 'test(/on_carrier/)'
for m in M5 X3 X4 X6; do run $m -p sweep --lib -E 'test(/blend::reach/)'; done
git checkout -q -- crates
echo ALLDONE
