#!/bin/bash
S=/root/.local/share/cad-work/boxfinish-m4; T=$S/tr21
( while [ ! -f $T/all5.end ]; do
    for p in $(pgrep -f "deps/all-.*--exact"); do
      e=$(ps -o etimes= -p $p 2>/dev/null | tr -d ' ')
      if [ -n "$e" ] && [ "$e" -gt 420 ]; then echo "$(date +%T) $e $(ps -o args= -p $p | sed 's/.*--exact //')" >> $T/watchdog.log; kill $p; fi
    done; sleep 20; done ) &
ON="BOXFINISH_M16=/dev/null BOXFINISH_M16_STEPS_MAX=7 BOXFINISH_M16_ON=7"
H=BOXFINISH_M19_HALVES=0.0125,0.025,0.05,0.1,0.2,0.4
A="BOXFINISH_M20_ANSWER_ONLY=1"
B="BOXFINISH_TRACE=1 BOXFINISH_M19_MEMBERS=1 BOXFINISH_M19_DIFF=1"
N="--failure-output never --success-output never"
cd $S/offhead && $S/c.sh offhead nextest run --no-run -p editor-core --features test-support > $T/b-ec5.log 2>&1 || { echo buildfail > $T/all5.end; exit 1; }
cut(){ env $B BOXFINISH_M20=$T/$1.m20 $H "${@:2}" $S/c.sh offhead nextest run -p editor-core --features test-support m19_tilted_cut --run-ignored all $N > $T/$1.out 2>&1; }
cut cut6-on-ao $ON $A
cut cut6-on $ON
cut cut6-off-ao $A
cut cut6-off
echo done > $T/cut6.end
cd $S/offhead/demos/tour && $S/c.sh offhead build --profile ci-tour > $T/b-tour5.log 2>&1 || { echo buildfail-tour > $T/all5.end; exit 1; }
s=$(date +%s)
env $B $A BOXFINISH_M20=$T/tour-off-ao.m20 timeout 1500 /home/user/boxfinish-m4-offhead-target/ci-tour/demo-tour certified > $T/tour-off-ao.out 2> /dev/null
echo "$? $(( $(date +%s)-s ))" > $T/tour-off-ao.end
cd $S/offhead
s=$(date +%s)
env $B $A BOXFINISH_M20=$T/corpus-off-ao.m20 timeout 3000 $S/c.sh offhead nextest run -p editor-core --features test-support --no-fail-fast $N > $T/corpus-off-ao.out 2>&1
echo "$? $(( $(date +%s)-s ))" > $T/corpus-off-ao.end
echo done > $T/all5.end
