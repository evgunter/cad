#!/bin/bash
# run_probe.sh <tree> <target> <tag> <filter>
cd "$1"
for eps in 1e-9 1e-12 1e-6; do
  CAD_TOLERANCE_EPS=$eps CARGO_TARGET_DIR=$2 RUST_MIN_STACK=8388608 cargo nextest run --profile ci -p topo --lib --run-ignored only -E "test(/$4/)" --no-capture -j 1 > /home/user/review-scratch/logs/probe-$3-$eps.log 2>&1
  echo "eps $eps exit $?" >> /home/user/review-scratch/logs/probe-$3-done.log
done
echo ALLDONE >> /home/user/review-scratch/logs/probe-$3-done.log
