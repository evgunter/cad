#!/bin/bash
S=/root/.local/share/cad-work/boxfinish-m4; T=$S/tr22
( while [ ! -f $T/m26.end ]; do
    for p in $(pgrep -f "deps/all-.*--exact"); do
      e=$(ps -o etimes= -p $p 2>/dev/null | tr -d ' ')
      if [ -n "$e" ] && [ "$e" -gt 600 ]; then echo "$(date +%T) $e $(ps -o args= -p $p | sed 's/.*--exact //')" >> $T/watchdog.log; kill $p; fi
    done; sleep 20; done ) &
N="--failure-output never --success-output never"
O="BOXFINISH_TRACE=1 BOXFINISH_M19_MEMBERS=1 BOXFINISH_M17=1 BOXFINISH_M16_VALUES=1"
H=BOXFINISH_M19_HALVES=0.05,0.1,0.2,0.4
cd $S/offhead
$S/c.sh offhead nextest run -p editor-core --features test-support --no-run > $T/m26-build-ec.log 2>&1 || { echo buildfail-ec > $T/m26.end; exit 1; }
env $O $H BOXFINISH_M26=16 BOXFINISH_M16=$T/m26-cut.tsv BOXFINISH_M20=$T/m26-cut.m20 $S/c.sh offhead nextest run -p editor-core --features test-support m19_tilted_cut --run-ignored all $N > $T/m26-cut.out 2>&1
echo done > $T/m26-cut.end
env $O BOXFINISH_M26=256 BOXFINISH_M16=$T/m26-corpus.tsv BOXFINISH_M20=$T/m26-corpus.m20 timeout 3300 $S/c.sh offhead nextest run -p editor-core --features test-support --no-fail-fast $N > $T/m26-corpus.out 2>&1
echo done > $T/m26-corpus.end
cd $S/offhead/demos/tour && $S/c.sh offhead build --profile ci-tour > $T/m26-build-tour.log 2>&1 || { echo buildfail-tour > $T/m26.end; exit 1; }
s=$(date +%s)
env $O BOXFINISH_M26=64 BOXFINISH_M16=$T/m26-tour.tsv BOXFINISH_M20=$T/m26-tour.m20 /home/user/boxfinish-m4-offhead-target/ci-tour/demo-tour certified > /dev/null 2> $T/m26-tour.err &
pid=$!
while kill -0 $pid 2>/dev/null; do
  if grep -q '^\[bf-drive\]' $T/m26-tour.err 2>/dev/null || [ $(( $(date +%s)-s )) -gt 2400 ]; then sleep 2; kill $pid; break; fi
  sleep 3
done
grep '^\[bf-drive\]\|^\[bf-leaf\] box' $T/m26-tour.err > $T/m26-tour.sum; : > $T/m26-tour.err
echo done > $T/m26.end
