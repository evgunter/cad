#!/bin/bash
# run.sh <mutant> <scope: narrow|wide>
M=$1; SCOPE=$2; D=/tmp/claude-0/s/845229488983/scratchpad/mut
cd /home/user/cad
cp $D/clearance.orig crates/topo/src/clearance.rs; cp $D/injective.orig crates/topo/src/injective.rs
$D/apply.sh $M > $D/$M.log 2>&1
export CARGO_PROFILE_DEV_OPT_LEVEL=1
if [ $SCOPE = wide ]; then TF='all()'; else TF='test(/presentation_rows/)'; fi
cargo nextest run -p topo --lib -j3 --no-fail-fast -E "$TF" >> $D/$M.log 2>&1
cargo nextest run -p sweep --test all -j3 --no-fail-fast -E 'test(/self_intersection_proves_injectivity|embedd|collar/)' >> $D/$M.log 2>&1
cp $D/clearance.orig crates/topo/src/clearance.rs; cp $D/injective.orig crates/topo/src/injective.rs
echo DONE >> $D/$M.log
