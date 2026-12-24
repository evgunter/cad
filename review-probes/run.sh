#!/bin/bash
# run.sh <tag> <secs> families... : each family with the rests asked and not, four at a time
S=/tmp/claude-0/s/796588781816/scratchpad; tag=$1; secs=$2; shift 2
B=${PROBE_BIN:-/home/user/tgt/release/examples/rest_ask_review_probe}
mkdir -p $S/$tag
for f in "$@"; do for m in on off; do echo "$f $m"; done; done | xargs -P 3 -L 1 bash -c '
S='$S'; tag='$tag'; B='$B'; f=$0; m=$1; mut=none; [ $m = off ] && mut=rest_off
PROBE_MUT=$mut timeout '$secs' $B $f > $S/$tag/$f.$m 2> $S/$tag/$f.$m.t || echo "TIMEOUT $f $m"'
