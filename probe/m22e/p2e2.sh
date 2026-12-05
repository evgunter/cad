#!/bin/bash
cd /home/user/cad
export CARGO_INCREMENTAL=0 CARGO_TARGET_DIR=/home/user/probe2-target
R=/home/user/probe2-scratch/runs-e
C="BOXFINISH_M20_ANSWER_ONLY=1 BOXFINISH_P2_LEAF=1 BOXFINISH_P2E_MEMBERS=100"
s=$(date +%s); env $C BOXFINISH_P2E_LEAVES=256 BOXFINISH_P2E_HALVES=0.02 BOXFINISH_P2E_MASKS=101,011 cargo nextest run -p editor-core --features test-support p2e_plate --run-ignored all --no-capture > $R/off-c.out 2>&1; echo "$? $(( $(date +%s)-s ))" > $R/off-c.end
s=$(date +%s); env $C BOXFINISH_P2E_LEAVES=1024 BOXFINISH_P2E_HALVES=0.1 BOXFINISH_P2E_MASKS=111 cargo nextest run -p editor-core --features test-support p2e_plate --run-ignored all --no-capture > $R/off-d.out 2>&1; echo "$? $(( $(date +%s)-s ))" > $R/off-d.end
echo done > $R/all2.end
