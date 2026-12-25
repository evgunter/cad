#!/bin/bash
# sweep.sh <main|head> <eps> <first> <last> <jobs> [timeout]: one process a seed and op, skipping done ones
t=$1; eps=$2; to=${6:-170}
export CAD_TOLERANCE_EPS=$eps
for s in $(seq $3 $4); do for op in U I AB BA; do echo $s $op; done; done |
xargs -P $5 -L1 bash -c 'f=out/'$t.$eps'.$0.$1; [ -s $f ] || { timeout '$to' ./bin-'$t' $0 $1 > $f.tmp 2>/dev/null; r=$?; [ $r = 0 ] || echo "$0 $1 EXIT $r" >> $f.tmp; mv $f.tmp $f; }'
