#!/bin/bash
# final.sh BIN : every figure for the report, one run at a time on an idle machine
cd /home/user/screwlog; B=./$1; date
for r in 1 2 3; do echo "##### pass $r"; for m in rod tap inside die; do ./table.sh $B $m 1 3 10 20 40; done; done
echo "##### holes, one cut each"; for n in 1 10 50; do timeout 600 $B mode=holes holes=$n turns=6; done
echo "##### holes, one gathered tool"; for n in 10 50; do timeout 600 $B mode=holes holes=$n turns=6 one=1; done
for m in rod tap inside die; do for t in 3 20; do timeout 900 ./angles.sh $B $m $t 24; done; done
echo "##### the general route, untagged"; for m in rod tap; do GENERAL=1 ./table.sh $B $m 1; done
date
