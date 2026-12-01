#!/bin/bash
export CARGO_TARGET_DIR=/home/user/r2-base-target CARGO_INCREMENTAL=0
cd /home/user/r2-base
cargo nextest run -p topo --lib --profile ci --no-capture -E 'test(review_r2)' > /home/user/r2-logs/base-probe2.log 2>&1
for eps in 1e-9 1e-12; do
  CAD_TOLERANCE_EPS=$eps cargo nextest run -p topo -p geom-brep --profile ci --no-fail-fast --test-threads 3 --status-level all --final-status-level none > /home/user/r2-logs/base-$eps.log 2>&1
  echo "done base $eps" >> /home/user/r2-logs/progress
done
cd /home/user/cad
export CARGO_TARGET_DIR=/home/user/r2-target
for eps in 1e-9 1e-12; do
  CAD_TOLERANCE_EPS=$eps cargo nextest run -p topo -p geom-brep --profile ci --no-fail-fast --test-threads 3 --status-level all --final-status-level none > /home/user/r2-logs/headall-$eps.log 2>&1
  echo "done head $eps" >> /home/user/r2-logs/progress
done
echo ALLDONE >> /home/user/r2-logs/progress
