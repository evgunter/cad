#!/bin/bash
set -u
S=/tmp/claude-0/s/520442314938/scratchpad
WT=$S/wc
export CARGO_TARGET_DIR=$S/target-census CARGO_PROFILE_DEV_OPT_LEVEL=1 CARGO_PROFILE_TEST_OPT_LEVEL=1 TMP_GATE=1
EXPR=$(sed 's/.*/test(=&)/' $S/census-tests.txt | paste -sd'|')
for side in base arm; do
  cd $WT
  git checkout -q -f --detach $( [ $side = base ] && echo 2970819785 || echo dcbdfe71bd )
  git apply $S/gate-validate.patch && cat $S/gate-clearance-append.rs >> crates/topo/src/clearance.rs || { echo "APPLY FAIL $side" >> $S/census.progress; exit 1; }
  date -u +"%H:%M start $side" >> $S/census.progress
  cargo nextest run -p sweep --test all --no-fail-fast --no-capture -E "$EXPR" > $S/census-$side.build 2>&1
  echo "EXIT $?" >> $S/census-$side.build
  grep -E "^TMPGATE" $S/census-$side.build > $S/census-$side.txt
  date -u +"%H:%M done $side" >> $S/census.progress
done
cd $WT && git checkout -q -f --detach 2970819785
echo ALLDONE >> $S/census.progress
