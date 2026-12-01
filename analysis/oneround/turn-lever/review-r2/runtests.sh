#!/bin/bash
# usage: runtests.sh <tree-dir> <target-dir> <eps> <label>
export CARGO_PROFILE_DEV_DEBUG=line-tables-only CARGO_PROFILE_TEST_DEBUG=line-tables-only CARGO_PROFILE_TEST_STRIP=debuginfo CARGO_PROFILE_DEV_OPT_LEVEL=1 CARGO_PROFILE_TEST_OPT_LEVEL=1 CARGO_PROFILE_DEV_LTO=off CARGO_PROFILE_TEST_LTO=off
S=/tmp/claude-0/-home-user-cad/48d423c1-293f-54ee-a7dc-c0dd191d0909
cd "$1" && CARGO_TARGET_DIR="$2" CAD_FUZZ_SEED=0x5eed CAD_TOLERANCE_EPS="$3" cargo nextest run --profile ci -p geom-brep -p topo --no-fail-fast --status-level all --final-status-level fail > $S/logs/test-$4.log 2>&1
echo "rc=$?" >> $S/logs/test-$4.log
