#!/bin/bash
# runm.sh <tag> <secs> families...: each on this head (rests asked) and on real main
S=/tmp/claude-0/s/796588781816/scratchpad; tag=$1; secs=$2; shift 2; mkdir -p $S/$tag
for f in "$@"; do for m in on off; do echo "$f $m"; done; done | xargs -P 4 -L 1 bash -c '
S='$S'; tag='$tag'; f=$0; m=$1; B=$S/probe_last; [ $m = off ] && B=$S/probe_main
timeout '$secs' $B "$f" > "$S/$tag/$f.$m" 2> "$S/$tag/$f.$m.t" || echo "TIMEOUT $f $m"'
