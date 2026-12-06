#!/bin/bash
# usage: m25run.sh <worktree> <target> <tag> <eps|default> [extra nextest args]
cd $1
export CARGO_INCREMENTAL=0 CARGO_TARGET_DIR=$2 CARGO_BUILD_JOBS=2 CARGO_PROFILE_DEV_OPT_LEVEL=1 CARGO_PROFILE_TEST_OPT_LEVEL=1 CARGO_PROFILE_DEV_LTO=off CARGO_PROFILE_TEST_LTO=off CARGO_PROFILE_TEST_STRIP=debuginfo RUSTC_WORKSPACE_WRAPPER=$1/scripts/rustc-test-crates-opt0.sh
R=/home/user/probe2-scratch/m25; mkdir -p $R
E=""; [ "$4" != default ] && E="CAD_TOLERANCE_EPS=$4"
s=$(date +%s)
env $E cargo nextest run --profile ci --ignore-default-filter --no-fail-fast --test-threads ${TT:-3} --failure-output final --success-output never -p geom-core -p geom-brep -p topo -p sweep -p editor-core --features editor-core/test-support "${@:5}" > $R/$3.out 2>&1
echo "$? $(( $(date +%s)-s ))" > $R/$3.end
