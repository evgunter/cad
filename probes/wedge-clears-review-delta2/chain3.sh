#!/bin/bash
W=~/.local/share/cad-work/wedge-clears-review; D=$W/d2
$D/mut.sh b3
source $W/env.sh; cd /home/user/cad; unset CAD_TOLERANCE_EPS
SRC="crates/topo/src/clearance.rs crates/topo/src/injective.rs"
S=self_intersection_proves_injectivity
python3 $D/patch.py NOX
cargo nextest run --no-run --profile ci -p topo -p sweep > $D/build-nox.log 2>&1
for i in 1 2; do cargo nextest run --profile ci --ignore-default-filter -p topo -p sweep -j 1 -E "test(=$S::every_drum_of_the_ring_family_holds_in_every_pose)" 2>&1 | grep -E "^\s+(PASS|FAIL)" | sed "s/^/nox /"; done > $D/alone-nox.log 2>&1
git checkout -q $SRC
echo done > $D/chain3.done
