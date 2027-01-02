#!/bin/bash
# run.sh <head|main> <eps> <cmd> <from> <count> [par]
S=/home/user/rv-11970-scratch; cd $S/out; par=${6:-3}; n=$(( $5 / par + 1 ))
for i in $(seq 0 $((par-1))); do CAD_TOLERANCE_EPS=$2 $S/hunt-$1 $3 $(( $4 + i*n )) $n > .$1.$2.$3.$i 2>/dev/null & done; wait
cat $(for i in $(seq 0 $((par-1))); do echo .$1.$2.$3.$i; done) > $3.$2.$1.txt; rm .$1.$2.$3.*
