#!/bin/bash
# mut.sh fault : each row by itself, 300 s cap
S=/tmp/claude-0/s/377668757204/scratchpad
B=$(ls -t /root/probe-mut/target/release/deps/rows-* | grep -v '\.d$' | head -1)
[ -n "$2" ] && export CAD_TOLERANCE_EPS=$2
FAULT=$1 timeout 900 $B --test-threads=1 > $S/out/rows-f$1-${2:-def}.txt 2>&1; echo "exit $?" >> $S/out/rows-f$1-${2:-def}.txt
