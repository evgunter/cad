#!/bin/bash
# M22c on the fixture bricks (topo) and the door's slab (sweep), arms 1-3 (4 by ARM4_ENV).
cd /home/user/cad
export CARGO_INCREMENTAL=0 CARGO_TARGET_DIR=/home/user/probe2-target
R=/home/user/probe2-scratch/runs
C="BOXFINISH_M20_ANSWER_ONLY=1"
ON="BOXFINISH_M16=/dev/null BOXFINISH_M16_STEPS_MAX=7 BOXFINISH_M16_ON=7"
arm(){ case $1 in 1) echo "";; 2) echo "$ON";; 3) echo "BOXFINISH_M14_FIX=1";; 4) echo "$ARM4_ENV";; esac; }
for a in ${ARMS:-1 2 3}; do
  s=$(date +%s); env $C $(arm $a) cargo nextest run -p topo m22c_probe --run-ignored all --no-capture > $R/bricks-a$a.out 2>&1; echo "$? $(( $(date +%s)-s ))" > $R/bricks-a$a.end
  s=$(date +%s); env $C $(arm $a) BOXFINISH_M16_RUN=p2 cargo run -q -p sweep --features test-support --example m14_slab_probe > $R/slab-a$a.out 2>&1; echo "$? $(( $(date +%s)-s ))" > $R/slab-a$a.end
done
echo done > $R/bodies.end
