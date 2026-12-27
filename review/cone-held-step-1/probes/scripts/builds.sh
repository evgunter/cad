#!/bin/bash
# build.sh <tree>
R=~/.local/share/cad-work/review-cone-held; cd $R/$1
export CARGO_TARGET_DIR=$R/target-$1-rel CARGO_PROFILE_RELEASE_OPT_LEVEL=1 CARGO_PROFILE_RELEASE_DEBUG=0 CARGO_INCREMENTAL=0 CARGO_PROFILE_RELEASE_CODEGEN_UNITS=64
local-scripts/with-build-slot.sh -- cargo build --release -p step-import --example cone_corpus --example symtime
echo EXIT $?
