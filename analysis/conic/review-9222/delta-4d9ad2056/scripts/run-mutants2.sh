#!/bin/bash
W=~/.local/share/cad-work/review-9222
cd /home/user/cad
run() { m=$1; shift; git checkout -q -- crates/*/src && python3 $W/mutant2.py $m && cargo nextest run --no-fail-fast "$@" > $W/m2-$m.log 2>&1; echo "$m exit=$? $(grep -E 'Summary' $W/m2-$m.log)"; grep -E '^\s+FAIL' $W/m2-$m.log | sort -u | cut -c1-200 | head -12; grep -E '^error(\[|:)' -A6 $W/m2-$m.log | head -12; }
GE='test(/on_carrier|azimuth/)'; CE='test(/chart_singularity/)'
for m in X1 X9 N5 U1 L1; do run $m -p geom --lib -E "$GE"; done
for m in T1 T2 T3 E1 E2 E4; do run $m -p geom-brep --lib -E "$CE"; done
run S1 -p sweep --lib -E 'test(/blend::reach/)'
run E3 -p step-import -E 'test(/singular/)'
git checkout -q -- crates/*/src
echo ALLDONE
