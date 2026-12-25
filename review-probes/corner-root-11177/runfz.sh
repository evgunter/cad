#!/bin/bash
# runfz.sh tree lo hi : one process per 10 seeds, 240 s cap each
S=/tmp/claude-0/s/377668757204/scratchpad
for ((i=$2;i<$3;i+=10)); do timeout 400 $S/fz-$1 fuzz $i $((i+10)) > $S/out/fz-$1-$i.txt 2>/dev/null; echo "exit $?" >> $S/out/fz-$1-$i.txt; done
