#!/bin/bash
# usage: summB.sh FILE OUTDIR
C=$1; O=$2
n=$(wc -l < $C)
for k in $(seq 0 $((n-1))); do f=$O/$k.txt; [ -f $f ] && grep -q "^exit" $f || continue
 name=$(sed -n "$((k+1))p" $C | cut -f1)
 rc=$(grep "^exit" $f | cut -d' ' -f2); t=$(grep "^exit" $f | cut -d' ' -f3 | cut -c1-6)
 if [ "$rc" = 124 ]; then v="NO ANSWER"; else v=$(grep "CLEARS=" $f | sed -E 's/.*(\[[a-z ]+\])? *CLEARS=(true|false) +([0-9.]+)s \| ([A-Za-z]+\(?[A-Za-z]*).*/\2 \4/' | tr '\n' ';'); fi
 p=$(grep -c "^PATCH width" $f); d=$(grep -c "PATCH declines" $f); a=$(grep "PATCH apart" $f | tail -1 | sed 's/PATCH //')
 echo "$k|$name|$v|${t}s|runs=$p patchdeclines=$d $a"
done
