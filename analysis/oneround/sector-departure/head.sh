#!/bin/bash
export CARGO_BUILD_JOBS=3 CARGO_INCREMENTAL=0 CARGO_TARGET_DIR=/home/user/sd-target
PKGS="-p topo -p geom-brep -p sweep -p editor-core -p step-import"
cd /home/user/cad
cargo nextest run $PKGS --profile ci --no-run > /home/user/sd-logs/m/build-head2.log 2>&1
echo "built head2 $(date -u +%H:%M) $(git rev-parse --short HEAD) dirty=$(git status --short crates | wc -l)" >> /home/user/sd-logs/m/progress
for eps in 1e-9 1e-12; do
  unset SD_PROBE
  CAD_TOLERANCE_EPS=$eps cargo nextest run $PKGS --profile ci --no-fail-fast --test-threads 3 --status-level all --final-status-level none > /home/user/sd-logs/m/head-$eps.log 2>&1
  echo "done head2 $eps $(date -u +%H:%M)" >> /home/user/sd-logs/m/progress
done
echo HEADDONE >> /home/user/sd-logs/m/progress
