#!/bin/bash
cd /home/user/cad
export CARGO_INCREMENTAL=0 CARGO_TARGET_DIR=/home/user/probe2-target
R=/home/user/probe2-scratch/runs-e4; mkdir -p $R
cargo nextest run --no-run -p editor-core --features test-support > $R/build.log 2>&1 || { echo buildfail > $R/all.end; exit 1; }
C="BOXFINISH_M20_ANSWER_ONLY=1 BOXFINISH_P2_LEAF=1 BOXFINISH_P2E_LEAVES=256 BOXFINISH_P2E_MEMBERS=100"
arm(){ case $1 in a4) echo "BOXFINISH_M17=/dev/null BOXFINISH_M22_ON=1";; a4b) echo "BOXFINISH_M17=/dev/null BOXFINISH_M22_ON=1 BOXFINISH_M22B_ON=1";; ctl) echo "BOXFINISH_M17=/dev/null";; off) echo "";; esac; }
run(){ s=$(date +%s); env $C $(arm $2) "${@:3}" cargo nextest run -p editor-core --features test-support p2e_plate --run-ignored all --no-capture > $R/$1.out 2>&1; echo "$? $(( $(date +%s)-s ))" > $R/$1.end; }
for a in a4 a4b ctl; do
  run $a-pairs $a BOXFINISH_P2E_HALVES=0.1 BOXFINISH_P2E_MASKS=110,101
  run $a-triple $a BOXFINISH_P2E_HALVES=0.05,0.1 BOXFINISH_P2E_MASKS=111
done
echo done > $R/all.end
