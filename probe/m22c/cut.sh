#!/bin/bash
# M22c on the tilted cut: arms 1-3 (and 4 by ARM4_ENV), answer-only in every arm.
cd /home/user/cad
export CARGO_INCREMENTAL=0 CARGO_TARGET_DIR=/home/user/probe2-target
R=/home/user/probe2-scratch/runs
H=${HALVES:-0.05,0.1,0.15,0.2,0.25,0.3,0.35,0.4,0.45}
C="BOXFINISH_M20_ANSWER_ONLY=1 BOXFINISH_P2_LEAF=1 BOXFINISH_P2_MEMBERS=100 BOXFINISH_P2_SKIP7=1 BOXFINISH_M19_HALVES=$H"
ON="BOXFINISH_M16=/dev/null BOXFINISH_M16_STEPS_MAX=7 BOXFINISH_M16_ON=7"
run(){ s=$(date +%s); env $C "${@:2}" cargo nextest run -p editor-core --features test-support m19_tilted_cut --run-ignored all --no-capture > $R/$1.out 2>&1; echo "$? $(( $(date +%s)-s ))" > $R/$1.end; }
for a in ${ARMS:-1 2 3}; do
  case $a in
    1) run cut-a1 ;;
    2) run cut-a2 $ON ;;
    3) run cut-a3 BOXFINISH_M14_FIX=1 ;;
    4) run cut-a4 $ARM4_ENV ;;
  esac
done
echo done > $R/cut.end
