#!/bin/bash
# gate_asks.sh BIN CRATE_DIR OUTDIR JOBS GB SECONDS TEST... : the gate's asks over
# a moving two-line corner, one process a test, each ask in a capped child
# (gate_hook.rs). RAYON_NUM_THREADS=1 keeps a test's leaves in order.
BIN=$1; CRATE=$2; OUT=$3; JOBS=$4; export GB=$5 SEC=$6; shift 6; export BIN OUT; mkdir -p $OUT; cd $CRATE
printf '%s\n' "$@" | xargs -P $JOBS -I{} bash -c 'f=$OUT/$(echo "{}" | sed "s/.*:://").tsv; rm -f $f; d=$(mktemp -d); [ -n "$TRACE" ] && { export GATE_ASKS_TRACE=$OUT/trace-$(basename $f .tsv); mkdir -p $GATE_ASKS_TRACE; export CAD_DOCBOX_OUT=/dev/null CAD_SPLIT_LOG=1; }; s=$SECONDS; TMPDIR=$d GATE_ASKS_OUT=$f GATE_ASKS_GB=$GB GATE_ASKS_S=$SEC RAYON_NUM_THREADS=1 RUST_MIN_STACK=16777216 $BIN --exact "{}" > $OUT/$(basename $f .tsv).out 2>&1; echo "{} rc=$? $((SECONDS-s))s"; rm -r $d'
