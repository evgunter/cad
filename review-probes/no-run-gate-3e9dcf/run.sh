#!/bin/bash
# run.sh BIN MUT LISTFILE THREADS -> failed names
S=/tmp/claude-0/s/857046633814/scratchpad
cd ${4:-$S/pair}/crates/topo
o=$S/out/mut-$2.log
REVIEW_MUT=$2 timeout ${T:-600} $S/$1 --exact --test-threads=2 $(cat $3) > $o 2>&1
echo "$2 rc=$? $(grep -h 'test result' $o | cut -c1-90) :: $(grep -E '^test .* FAILED' $o | sed 's/^test //; s/ \.\.\. FAILED//' | sort | tr '\n' ' ')"
