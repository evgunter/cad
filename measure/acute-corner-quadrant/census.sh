#!/bin/bash
# The census door, main (merge base) then the branch head, same worktree.
set -u
D=/home/user/acq-scratch/census
WT=/home/user/acq-census
export CARGO_TARGET_DIR=/home/user/acq-census-target CARGO_PROFILE_DEV_OPT_LEVEL=1 CARGO_PROFILE_TEST_OPT_LEVEL=1 TMP_GATE=1
EXPR=$(sed 's/.*/test(=&)/' $D/census-tests.txt | paste -sd'|')
for side in base arm; do
  cd $WT
  git checkout -q -f --detach $( [ $side = base ] && echo $BASE_SHA || echo $ARM_SHA )
  git apply $D/validate.patch || { echo "APPLY FAIL $side" >> $D/progress; exit 1; }
  cat $D/clearance-append.rs >> crates/topo/src/clearance.rs
  date -u +"%H:%M start $side $(git rev-parse --short HEAD)" >> $D/progress
  cargo nextest run -p sweep --test all --no-fail-fast --no-capture -E "$EXPR" > $D/$side.build 2>&1
  echo "EXIT $?" >> $D/$side.build
  grep -E "^TMPGATE" $D/$side.build > $D/census-$side.txt
  date -u +"%H:%M done $side" >> $D/progress
done
cd $WT && git checkout -q -f --detach $BASE_SHA
echo ALLDONE >> $D/progress
