#!/bin/bash
# buildt.sh <tree> <pkg...>
R=~/.local/share/cad-work/review-cone-held; cd $R/$1; T=$1; shift
export CARGO_TARGET_DIR=$R/target-$T-test CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_INCREMENTAL=0
P=""; for p in "$@"; do P="$P -p $p"; done
local-scripts/with-build-slot.sh -- cargo nextest run --cargo-profile dev --profile ci --no-run -j 2 $P
echo EXIT $?
