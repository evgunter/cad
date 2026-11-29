#!/bin/bash
# usage: m20sw2.sh <suffix> "<modes: off on>" [ENV=..]
S=/root/.local/share/cad-work/boxfinish-m4; T=$S/tr21; sfx=$1; modes=$2; shift 2
ON="BOXFINISH_M16=/dev/null BOXFINISH_M16_STEPS_MAX=7 BOXFINISH_M16_ON=7"
H=BOXFINISH_M19_HALVES=0.05,0.1,0.2,0.4
for v in $modes; do
  E=; [ $v = on ] && E=$ON
  cd $S/offhead
  s=$(date +%s)
  env BOXFINISH_TRACE=1 BOXFINISH_M20=$T/corpus-$v$sfx.m20 BOXFINISH_M19_MEMBERS=1 $E "$@" timeout 3000 $S/c.sh offhead nextest run -p editor-core --features test-support --no-fail-fast --failure-output never --success-output never > $T/corpus-$v$sfx.out 2>&1
  echo "$? $(( $(date +%s)-s ))" > $T/corpus-$v$sfx.end
  env BOXFINISH_TRACE=1 BOXFINISH_M20=$T/cut-$v$sfx.m20 BOXFINISH_M19_MEMBERS=1 $H $E "$@" $S/c.sh offhead nextest run -p editor-core --features test-support m19_tilted_cut --run-ignored all --failure-output never --success-output never > $T/cut-$v$sfx.out 2>&1
  cd $S/offhead/demos/tour
  s=$(date +%s)
  env BOXFINISH_TRACE=1 BOXFINISH_M20=$T/tour-$v$sfx.m20 BOXFINISH_M19_MEMBERS=1 $E "$@" timeout 1500 /home/user/boxfinish-m4-offhead-target/ci-tour/demo-tour certified > $T/tour-$v$sfx.out 2> /dev/null
  echo "$? $(( $(date +%s)-s ))" > $T/tour-$v$sfx.end
done
echo done > $T/chain$sfx.end
