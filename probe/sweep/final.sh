#!/bin/bash
# final.sh TREE MAIN: the final run, in the orchestrator's order, each part a directory of result files that a
# restart resumes. TREE and MAIN are names registered by bin.NAME (a test binary) and swp-NAME (its checkout).
cd /home/user/swp-out; T=$1; M=$2; export ZZ_LEAVES=1
K=$(for i in $(seq 0 36); do echo kitchen_sink#v$i; done)
part(){ d=$1; shift; [ -f $d/done ] || "$@"; }
# 0. TREE's own main over every variable, for the lists: what certifies there now, not on the main of 2026-12-22
ZZ_SET=every TREES=$M part y1 python3 batch.py y1 4 240 8 $(cat e1.txt) $K
ZZ_SET=wide TREES=$M part y2 python3 batch.py y2 4 240 8 $(cat screen.txt) $(for k in $K; do echo $k~1e-4; done)
for d in y1 y2; do for f in $d/*.$M; do head -1 $f | grep -q ' ok ' && grep -aqE '^ROW .*\|c[0-9]+ r0 ' "$f" && basename "$f" .$M; done > certs-$d.txt; done
sort -u certs-y1.txt certs-narrow.txt > l1.txt; sort -u certs-y2.txt certs-1e-4.txt > l2.txt
# 1. the 450 at eps/16: every single variable that certified on main 070c2daef1 (certs-narrow.txt)
ZZ_SET=every TREES=$T part z1 python3 batch.py z1 4 240 6 $(cat l1.txt)
# 2. the 1e-4 screen: the variables that certified on main at 1e-4 (certs-1e-4.txt)
ZZ_SET=wide TREES=$T part z2 python3 batch.py z2 4 240 5 $(cat l2.txt)
# 3. pin_in_bore#v0 and the nine tube variables at 1e-5 to 1e-7
L=""; for w in 1e-5 1e-6 1e-7; do for v in pin_in_bore#v0 tube_arc#v{0,1,2,3} hollow_tube_elbow#v{0,1,2,3,4}; do L="$L $v~$w"; done; done
ZZ_SET=wide ZZ_W=1e-5,1e-6,1e-7 TREES=$T part z3 python3 batch.py z3 4 240 3 $L
# 4. the lofts and the narrow cases the deletion alone lost
ZZ_SET=narrow TREES=$T part z4 python3 batch.py z4 4 240 2 loft_width loft_height loft_placed loft_other loft_other_union loft_prism#v{3,9,16,22} heat_sink#v12 tube_arc#all4 hollow_tube_elbow#all5
# 5. three quiet rounds, one process at a time; for release, register the release binaries as $T-rel and $M-rel
for k in 1 2 3; do for t in "$M,$T" "$M-rel,$T-rel"; do [ -f bin.${t#*,} ] && ZZ_SET=every TREES=$t python3 batch.py z5-$k 1 240 1 pin_in_bore#v37 kitchen_sink#v4 heat_sink#v7 blocks_on_one_floor#v8 measured_web#v6 hollow_tube_elbow#v0; done; done
echo f > final.done
