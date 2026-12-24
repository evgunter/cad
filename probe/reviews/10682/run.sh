#!/bin/bash
# run.sh BIN OUT PROCS LIMIT_S kind:from:to ... — shards in parallel, each under a time limit
B=$1 O=$2 P=$3 L=$4; shift 4; mkdir -p $O
export RUST_MIN_STACK=8388608 B O L
printf '%s\n' "$@" | xargs -P $P -I{} bash -c 'IFS=: read k f t <<< "{}"; KIND=$k FROM=$f TO=$t timeout $L $B probe_draws::draws --exact --nocapture > $O/$k-$f.txt 2>/dev/null || echo "shard {} exit $?"'
