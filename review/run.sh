#!/bin/bash
# run.sh HARNESS MODE SEED COUNT : draws, reads, and reports.
S=/tmp/claude-0/s/931986972901/scratchpad/k6; D=$(dirname $0); H=$1; T=$2_$3
python3 $D/gen.py $3 $4 $2 > $S/$T.txt && $H < $S/$T.txt 2> $S/$T.err | $S/oracle > $S/$T.out && python3 $D/report.py $S/$T.out
