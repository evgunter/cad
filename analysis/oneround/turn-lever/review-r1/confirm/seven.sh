#!/bin/bash
cd /home/user/cad
export CARGO_TARGET_DIR=/home/user/tgt-head CARGO_INCREMENTAL=0
out=/home/user/rv/k/seven.txt; : > $out
for e in 1e-9 1e-12; do CAD_TOLERANCE_EPS=$e CAD_FUZZ_SEED=0x2 cargo nextest run --profile ci -p sweep -E 'test(far_bodies_covers_hold_their_vertices_r1)' --no-capture > /home/user/rv/k/seven-$e.log 2>&1; echo "merged head eps=$e rc=$? lines=$(grep -c '^FAR' /home/user/rv/k/seven-$e.log) notclean=$(grep '^FAR' /home/user/rv/k/seven-$e.log | grep -vc 'positive=0 negative=0 logged-undecided=0')" >> $out; done
for e in 1e-9 1e-12; do CAD_TOLERANCE_EPS=$e cargo nextest run --profile ci -p topo --lib -E 'test(a_far_bricks_plane_covers_hold_their_vertices) | test(/cone/)' > /home/user/rv/k/seven-topo-$e.log 2>&1; echo "topo rows eps=$e rc=$? $(grep -E '^\s+Summary' /home/user/rv/k/seven-topo-$e.log | cut -c1-120)" >> $out; done
echo done >> $out
