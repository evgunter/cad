#!/bin/bash
export CARGO_BUILD_JOBS=3 CARGO_INCREMENTAL=0 CARGO_TARGET_DIR=/home/user/sd-target
PKGS="-p topo -p geom-brep -p sweep -p editor-core -p step-import"
cd /home/user/sd-probe
cargo nextest run $PKGS --profile ci --no-run > /home/user/sd-logs/m/build-probe.log 2>&1
echo "built probe $(date -u +%H:%M)" >> /home/user/sd-logs/m/progress
for eps in 1e-9 1e-12; do
  export SD_PROBE=/home/user/sd-logs/m/probe-$eps.tsv; rm -f "$SD_PROBE"
  CAD_TOLERANCE_EPS=$eps cargo nextest run $PKGS --profile ci --no-fail-fast --test-threads 3 --status-level all --final-status-level none > /home/user/sd-logs/m/probe-$eps.log 2>&1
  echo "done probe $eps $(date -u +%H:%M)" >> /home/user/sd-logs/m/progress
done
echo ALLDONE >> /home/user/sd-logs/m/progress
