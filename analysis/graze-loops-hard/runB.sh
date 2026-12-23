#!/bin/bash
# usage: runB.sh FILE LIMIT OUTDIR k...
SL=/tmp/claude-0/s/210873361641/scratchpad/targetB/release/examples/small_loop
export SL C=$1 LIM=$2 O=$3; shift 3
mkdir -p $O
run() { k=$1; l=$(sed -n "$((k+1))p" $C); e=$(echo "$l" | cut -f2); sp=$(echo "$l" | cut -f8); [ -z "$sp" ] && sp="-1 0"
  s=$(date +%s.%N); CAD_TOLERANCE_EPS=$e PATCHLOG=1 SPAN="$sp" CASES=$C LINE=$k timeout $LIM $SL > $O/$k.txt 2>&1; rc=$?
  echo "exit $rc $(echo "$(date +%s.%N) - $s" | bc)" >> $O/$k.txt; }
export -f run
printf '%s\n' "$@" | xargs -P 3 -I{} bash -c 'run {}'
