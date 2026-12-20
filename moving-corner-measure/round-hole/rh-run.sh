#!/bin/bash
D=$D; B=/home/user/rh-target/debug/deps/all-dc6a8c58d6364b12
run() { # tag leaf env...
  local tag=$1 leaf=$2; shift 2
  ( ulimit -v 10000000; cd /home/user/rh-wt; exec env RUST_MIN_STACK=8388608 CAD_GATE_LOG=1 CAD_DOCBOX_OUT=$D/rh-$tag.tsv CAD_LEAVES=$leaf "$@" timeout 400 $B --exact witness_premises_rows::scratch_notch_leaves --include-ignored --nocapture ) > $D/rh-$tag.out 2>&1
  echo "$tag rc=$?" >> $D/rh-run.log
}
: > $D/rh-run.log
for leaf in a11:-0.03125:-0.0078125 a17:-0.0078125:-0.001953125; do
  n=${leaf%%:*}; l=${leaf#*:}
  run $n-off $l
  for m in S1 S2 S3 S23; do run $n-$m $l CAD_OZ_MODE=$m; done
  run $n-all $l CAD_ORDER_ZERO=1
done
echo done > $D/rh-run.done
