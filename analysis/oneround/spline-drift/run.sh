#!/usr/bin/env bash
# U2 base-against-head: battery and meter. Usage: run.sh
set -u
OUT=/home/user/u2-scratch/results; mkdir -p $OUT
export CAD_FUZZ_SEED=0x5eed0002
for side in ${SIDES:-base head}; do
  export CARGO_TARGET_DIR=/home/user/u2-$side-target
  cd /home/user/u2-$side
  [ -n "${SKIP_BATTERY:-}" ] && [ "$side" = base ] || { rm -f $OUT/$side-battery.tsv; for eps in 1e-9 1e-12; do
    U2_OUT=$OUT/$side-battery.tsv CAD_TOLERANCE_EPS=$eps cargo nextest run -p topo -p geom-brep --lib -E 'test(/u2_battery/)' --no-fail-fast > $OUT/$side-battery-$eps.log 2>&1
    echo "$side battery $eps exit=$?" >> $OUT/done.txt
  done; }
  for eps in 1e-9 1e-12; do
    rm -f $OUT/$side-meter-$eps.tsv
    U2_METER=$OUT/$side-meter-$eps.tsv CAD_TOLERANCE_EPS=$eps cargo nextest run --profile ci -p topo -p geom-brep --lib --tests -E 'test(/spline|trim|incidence/) & !test(/u2_battery/)' --no-fail-fast > $OUT/$side-meter-$eps.log 2>&1
    echo "$side meter $eps exit=$?" >> $OUT/done.txt
  done
done
echo finished >> $OUT/done.txt
