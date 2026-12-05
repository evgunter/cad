#!/bin/bash
# M22e: the plate, 1/2/3 parameters varying, reading off and on, answer-only on.
cd /home/user/cad
export CARGO_INCREMENTAL=0 CARGO_TARGET_DIR=/home/user/probe2-target
R=/home/user/probe2-scratch/runs-e; mkdir -p $R
cargo nextest run --no-run -p editor-core --features test-support > $R/build.log 2>&1 || { echo buildfail > $R/all.end; exit 1; }
ON="BOXFINISH_M16=/dev/null BOXFINISH_M16_STEPS_MAX=7 BOXFINISH_M16_ON=7"
C="BOXFINISH_M20_ANSWER_ONLY=1 BOXFINISH_P2_LEAF=1 BOXFINISH_P2E_LEAVES=256 BOXFINISH_P2E_MEMBERS=100"
run(){ s=$(date +%s); env $C "${@:2}" cargo nextest run -p editor-core --features test-support p2e_plate --run-ignored all --no-capture > $R/$1.out 2>&1; echo "$? $(( $(date +%s)-s ))" > $R/$1.end; }
for arm in off on; do
  X=""; [ $arm = on ] && X="$ON"
  run $arm-a BOXFINISH_P2E_HALVES=0.05,0.1 BOXFINISH_P2E_MASKS=100,010,001,110,101,011,111 $X
  run $arm-b BOXFINISH_P2E_HALVES=0.02 BOXFINISH_P2E_MASKS=100,010,001,110,111 $X
done
echo done > $R/all.end
