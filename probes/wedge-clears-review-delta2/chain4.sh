#!/bin/bash
W=~/.local/share/cad-work/wedge-clears-review; D=$W/d2
export CARGO_TARGET_DIR=/home/user/review-target CARGO_BUILD_JOBS=3
unset CAD_TOLERANCE_EPS RUSTC_WORKSPACE_WRAPPER
cd $D/wtbase/demos/tour && cargo run --release --example embed_walk 2> $D/tour-main.err > $D/tour-main.raw
grep '^WALK' $D/tour-main.raw > $D/tour-main.txt
echo done > $D/chain4.done
