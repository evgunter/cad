#!/bin/bash
set -u
S=/tmp/claude-0/s/620026057942/scratchpad
WT=$S/cwt
export CARGO_TARGET_DIR=/home/user/pinch-rev-a-census-target CARGO_PROFILE_DEV_OPT_LEVEL=1 CARGO_PROFILE_TEST_OPT_LEVEL=1 TMP_GATE=1
EXPR=$(sed 's/.*/test(=&)/' $S/census-tests.txt | paste -sd'|')
for side in base arm; do
  cd $WT
  git checkout -q -f --detach $( [ $side = base ] && echo 29708197855ed1b18b69965aebdad94b013d7f8c || echo 21991d421d4a39cd3b2ed898ae4a5dee00c67d76 )
  git apply $S/probe-main.patch || { echo "APPLY FAIL $side" >> $S/census.progress; exit 1; }
  date -u +"%H:%M start $side" >> $S/census.progress
  cargo nextest run -p sweep --test all --no-fail-fast --no-capture -E "$EXPR" > $S/census-$side.build 2>&1
  echo "EXIT $?" >> $S/census-$side.build
  grep -E "^TMPGATE" $S/census-$side.build > $S/census-$side.txt
  date -u +"%H:%M done $side" >> $S/census.progress
done
echo ALLDONE >> $S/census.progress
