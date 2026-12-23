#!/bin/bash
# usage: runH.sh FILE LIMIT k...   (prints one summary line a case)
SL=/tmp/claude-0/s/210873361641/scratchpad/targetB/release/examples/small_loop
C=$1; LIM=$2; shift 2
for k in "$@"; do l=$(sed -n "$((k+1))p" $C); e=$(echo "$l" | cut -f2); sp=$(echo "$l" | cut -f8)
 o=$(CAD_TOLERANCE_EPS=$e PATCHLOG=1 SPAN="$sp" CASES=$C LINE=$k timeout $LIM $SL 2>&1); rc=$?
 r=$(echo "$o" | grep -c "^RISES alone"); pl=$(echo "$o" | grep "^PATCH" | tail -2 | tr '\n' ' ' | cut -c1-170)
 v=$(echo "$o" | grep "CLEARS=" | sed -E 's/ +/ /g' | cut -c1-110)
 [ $rc = 124 ] && v="$(echo "$l" | cut -f1) NO ANSWER in $LIM s"
 echo "$v | rises-alone=$r | $pl"
done
