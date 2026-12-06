#!/bin/bash
# usage: m25box.sh <arm: x|main> <test> <tag> [env...]
W=/home/user/m25-$1; cd $W
export CARGO_INCREMENTAL=0 CARGO_TARGET_DIR=/home/user/m25-$1-target CARGO_BUILD_JOBS=2 CARGO_PROFILE_DEV_OPT_LEVEL=1 CARGO_PROFILE_TEST_OPT_LEVEL=1 CARGO_PROFILE_DEV_LTO=off CARGO_PROFILE_TEST_LTO=off CARGO_PROFILE_TEST_STRIP=debuginfo RUSTC_WORKSPACE_WRAPPER=$W/scripts/rustc-test-crates-opt0.sh
R=/home/user/probe2-scratch/m25; s=$(date +%s)
env "${@:4}" cargo nextest run -p editor-core --features test-support $2 --run-ignored all --no-capture > $R/$3.out 2>&1
echo "$? $(( $(date +%s)-s ))" > $R/$3.end
