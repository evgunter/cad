#!/bin/bash
S=/tmp/claude-0/-home-user-cad/67a9c130-212f-512f-9743-ef1792e74fba/scratchpad
B=$(ls -t /home/user/fold-measure-target/debug/deps/all-* | grep -v '\.d$' | head -1)
O=/home/user/fold-measure/measure/embedchart-fold-back-fix/sphere2
cd /home/user/fold-measure/crates/sweep
pair() {
  t=$1; n=${t//::/__}
  s=$(date +%s); env TMP_GATE=1 TMP_PR8050=1 timeout 400 $B --exact $t --nocapture > $O/before/$n.txt 2>&1; echo "rc=$? secs=$(( $(date +%s)-s ))" >> $O/before/$n.txt
  s=$(date +%s); env TMP_GATE=1 TMP_RPE=1 timeout 400 $B --exact $t --nocapture > $O/after/$n.txt 2>&1; echo "rc=$? secs=$(( $(date +%s)-s ))" >> $O/after/$n.txt
}
export -f pair; export B O
xargs -P 3 -I{} bash -c "pair {}" < $S/rerun2.txt
echo DONE > $O/done
