#!/usr/bin/env bash
OUT=/home/user/u2-scratch/results2; mkdir -p $OUT
export CAD_FUZZ_SEED=0x5eed0002
for side in head base; do
  export CARGO_TARGET_DIR=/home/user/u2-$side-target
  cd /home/user/u2-$side
  rm -f $OUT/$side-battery.tsv
  for eps in 1e-9 1e-12; do
    U2_OUT=$OUT/$side-battery.tsv CAD_TOLERANCE_EPS=$eps cargo nextest run -p topo -p geom-brep --lib -E 'test(/u2_battery/)' --no-fail-fast > $OUT/$side-battery-$eps.log 2>&1
    echo "$side battery $eps exit=$?" >> $OUT/done.txt
  done
done
echo finished >> $OUT/done.txt
