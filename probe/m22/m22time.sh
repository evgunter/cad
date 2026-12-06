#!/bin/bash
# lean timing: today / A1 / A1-first / A3 / A3-first on the tour's first drive and the cut; slab members
S=/root/.local/share/cad-work/boxfinish-m4; T=$S/tr22
N="--failure-output never --success-output never"
H=BOXFINISH_M19_HALVES=0.05,0.1,0.2,0.4
cd $S/offhead
$S/c.sh offhead nextest run -p editor-core --features test-support m22_slab_members_either_side_of_zero_depth --run-ignored all --no-capture > $T/slab-members.out 2>&1
tour(){ tag=$1; shift
  cd $S/offhead/demos/tour; s=$(date +%s)
  env BOXFINISH_TRACE=1 "$@" /home/user/boxfinish-m4-offhead-target/ci-tour/demo-tour certified > /dev/null 2> $T/t-$tag.err &
  pid=$!
  while kill -0 $pid 2>/dev/null; do
    if grep -q '^\[bf-drive\]' $T/t-$tag.err 2>/dev/null || [ $(( $(date +%s)-s )) -gt 1500 ]; then sleep 2; kill $pid; break; fi
    sleep 3
  done
  grep '^\[bf-drive\]\|^\[bf-leaf\] box' $T/t-$tag.err > $T/t-$tag.sum; rm -f $T/t-$tag.err
}
cut(){ tag=$1; shift; cd $S/offhead; env BOXFINISH_TRACE=1 BOXFINISH_M20=$T/tc-$tag.m20 BOXFINISH_M19_MEMBERS=1 $H "$@" $S/c.sh offhead nextest run -p editor-core --features test-support m19_tilted_cut --run-ignored all $N > $T/tc-$tag.out 2>&1; }
A1="BOXFINISH_M17=1 BOXFINISH_M16_VALUES=1 BOXFINISH_M22_ON=1"
for r in 1 2; do
  tour today$r
  tour a1$r $A1
  tour a1f$r $A1 BOXFINISH_M22_FIRST=1
  tour a3$r $A1 BOXFINISH_M22B_ON=1
  tour a3f$r $A1 BOXFINISH_M22B_ON=1 BOXFINISH_M22_FIRST=1
done
AO=BOXFINISH_M20_ANSWER_ONLY=1
cut today $AO; cut a1 $AO $A1; cut a1f $AO $A1 BOXFINISH_M22_FIRST=1; cut a3 $AO $A1 BOXFINISH_M22B_ON=1; cut a3f $AO $A1 BOXFINISH_M22B_ON=1 BOXFINISH_M22_FIRST=1
echo done > $T/time.end
