#!/bin/bash
# M22c arms 4 / 4b / control: fixtures then cut. Answer-only on.
cd /home/user/cad
export CARGO_INCREMENTAL=0 CARGO_TARGET_DIR=/home/user/probe2-target
R=/home/user/probe2-scratch/runs4; mkdir -p $R
A="BOXFINISH_M20_ANSWER_ONLY=1"
arm(){ case $1 in a4) echo "BOXFINISH_M17=/dev/null BOXFINISH_M22_ON=1";; a4b) echo "BOXFINISH_M17=/dev/null BOXFINISH_M22_ON=1 BOXFINISH_M22B_ON=1";; ctl) echo "BOXFINISH_M17=/dev/null";; esac; }
for a in a4 a4b ctl; do
  s=$(date +%s); env $A $(arm $a) cargo nextest run -p topo m22c_probe --run-ignored all --no-capture > $R/bricks-$a.out 2>&1; echo "$? $(( $(date +%s)-s ))" > $R/bricks-$a.end
  s=$(date +%s); env $A $(arm $a) BOXFINISH_M16_RUN=p2 cargo run -q -p sweep --features test-support --example m14_slab_probe > $R/slab-$a.out 2>&1; echo "$? $(( $(date +%s)-s ))" > $R/slab-$a.end
done
H=0.05,0.1,0.15,0.2,0.25,0.3,0.35,0.4,0.45
for a in a4 a4b ctl; do
  X=""; [ $a != ctl ] || X="BOXFINISH_P2_SKIP7=1"
  s=$(date +%s); env $A $(arm $a) $X BOXFINISH_P2_LEAF=1 BOXFINISH_P2_MEMBERS=100 BOXFINISH_M19_HALVES=$H cargo nextest run -p editor-core --features test-support m19_tilted_cut --run-ignored all --no-capture > $R/cut-$a.out 2>&1; echo "$? $(( $(date +%s)-s ))" > $R/cut-$a.end
done
echo done > $R/all.end
