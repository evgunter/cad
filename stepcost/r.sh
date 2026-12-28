#!/bin/bash
# r.sh <out> <eps|-> <every> <limit s> <test> [VAR=..]
[ "$3" -lt 1000 ] && { echo "sampling step too small" >&2; exit 2; }
out=/home/user/log/$1; eps=$2; every=$3; lim=$4; t=$5; shift 5
mkdir -p $out; cd /home/user/rec/crates/sweep
[ "$eps" != - ] && export CAD_TOLERANCE_EPS=$eps
export "$@" STEP_LOG=$out STEP_STACK=$every RAYON_NUM_THREADS=1 CAD_FUZZ_SEED=1 RUST_MIN_STACK=8388608 INSTA_UPDATE=no STEP_LABEL=
s=$(date +%s); timeout $lim ${BIN:-/home/user/lane-target/release/deps/all-17edfbcc65ec910a} --exact $t --nocapture --include-ignored > $out/$(echo $t|tr : _).txt 2>&1; echo "$? $(( $(date +%s)-s ))s $eps $t" >> /home/user/log/done.txt
