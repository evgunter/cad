#!/bin/bash
# usage: runP.sh FILE k...  : the stage's answer and the rim edge's read, one line a case
SL=/tmp/claude-0/s/210873361641/scratchpad/targetB/release/examples/small_loop
C=$1; shift
for k in "$@"; do l=$(sed -n "$((k+1))p" $C); [ -z "$l" ] && continue; e=$(echo "$l" | cut -f2)
 o=$(CAD_TOLERANCE_EPS=$e PATCHLOG=1 SPAN="-1 0" CASES=$C LINE=$k timeout 120 $SL 2>&1); rc=$?
 v=$(echo "$o" | grep "CLEARS=" | sed -E 's/.*CLEARS=(true|false) +([0-9.]+s) \| ([A-Za-z]+\(?[A-Za-z]*).*/\1 \3 \2/'); [ $rc = 124 ] && v="NO ANSWER"
 p=$(echo "$o" | grep "^PATCH width" | tail -1 | sed -E 's/PATCH (width=[^ ]+ rims=[0-9]+).*(live=[0-9]+).*/\1 \2/')
 ed=$(CAD_TOLERANCE_EPS=$e EDGE=1 CASES=$C LINE=$k timeout 120 $SL 2>&1 | grep "rim edge" | sed -E 's/.*against the wall: //' | cut -c1-60)
 echo "$k|$(echo "$l" | cut -f1)|stage: $v [$p]|edge: $ed"
done
