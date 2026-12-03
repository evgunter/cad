#!/bin/bash
S=/tmp/claude-0/-home-user-cad/67a9c130-212f-512f-9743-ef1792e74fba/scratchpad
B=$(ls -t /home/user/fold-measure-target/debug/deps/all-* | grep -v '\.d$' | head -1)
O=/home/user/fold-measure/measure/embedchart-fold-back-fix/sphere
cd /home/user/fold-measure/crates/sweep
one() { # side test
  f=$O/$1/${2//::/__}.txt
  if [ $1 = before ]; then env TMP_GATE=1 TMP_PR8050=1 timeout 300 $B --exact $2 --nocapture > $f 2>&1; else env TMP_GATE=1 TMP_RPE=1 timeout 300 $B --exact $2 --nocapture > $f 2>&1; fi
  echo "rc=$?" >> $f
}
export -f one; export B O
for side in before after; do
  xargs -P 3 -I{} bash -c "one $side {}" < $S/sphere-tests.txt
done
echo DONE > $O/done
