#!/bin/bash
# usage: bsteep-census.sh  — base (main + harness) then arm (branch head + harness), same worktree
set -u
S=/tmp/claude-0/s/074949453387/scratchpad
WT=/home/user/bsteep-wt
export CARGO_TARGET_DIR=/home/user/bsteep-census-target CARGO_PROFILE_DEV_OPT_LEVEL=1 CARGO_PROFILE_TEST_OPT_LEVEL=1 TMP_GATE=1
EXPR=$(sed 's/.*/test(=&)/' $S/bsteep-census-tests.txt | paste -sd'|')
for side in base arm; do
  cd $WT
  git checkout -q -f --detach $( [ $side = base ] && echo f6f1dd25ae6df8977a4cbdf9e478ea8f789b8689 || echo 4fc335b74f23f01844930eacffcde38eb0d4e2c5 )
  git apply $S/bsteep-harness-main.patch || { echo "APPLY FAIL $side" >> $S/bsteep-census.progress; exit 1; }
  date -u +"%H:%M start $side" >> $S/bsteep-census.progress
  cargo nextest run -p sweep --test all --no-fail-fast --no-capture -E "$EXPR" > $S/bsteep-census-$side.build 2>&1
  echo "EXIT $?" >> $S/bsteep-census-$side.build
  grep -E "^TMPGATE" $S/bsteep-census-$side.build > $S/bsteep-census-$side.txt
  date -u +"%H:%M done $side" >> $S/bsteep-census.progress
done
cd $WT && git checkout -q -f --detach f6f1dd25ae6df8977a4cbdf9e478ea8f789b8689
echo ALLDONE >> $S/bsteep-census.progress
