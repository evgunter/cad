#!/bin/bash
# run.sh <head|base> <eps> <seed0> <count> : one process a seed, each within 400 s
cd /home/user/rv-harness/out
for s in $(seq $3 $(($3+$4-1))); do CAD_TOLERANCE_EPS=$2 timeout 400 /home/user/rv-h-$1/release/rvh sweep $s 1 > $1.$2.$s.txt 2>/dev/null; echo "$s $?" >> $1.$2.status; done
