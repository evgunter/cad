#!/bin/bash
S=/root/.local/share/cad-work/boxfinish-m4; T=$S/tr22
( while [ ! -f $T/d.end ]; do
    for p in $(pgrep -f "deps/all-.*--exact"); do
      e=$(ps -o etimes= -p $p 2>/dev/null | tr -d ' ')
      if [ -n "$e" ] && [ "$e" -gt 600 ]; then echo "$(date +%T) $e $(ps -o args= -p $p | sed 's/.*--exact //')" >> $T/watchdog.log; kill $p; fi
    done; sleep 20; done ) &
N="--failure-output never --success-output never"
H=BOXFINISH_M19_HALVES=0.05,0.1,0.2,0.4
A3="BOXFINISH_M17=1 BOXFINISH_M16_VALUES=1 BOXFINISH_M22_ON=1 BOXFINISH_M22B_ON=1"
build(){ cd $S/offhead && $S/c.sh offhead nextest run --no-run -p editor-core --features test-support > $T/b-$1-ec.log 2>&1 || return 1
         cd $S/offhead/demos/tour && $S/c.sh offhead build --profile ci-tour > $T/b-$1-tour.log 2>&1 || return 1; }
tourfirst(){ tag=$1; shift
  cd $S/offhead/demos/tour; s=$(date +%s)
  env BOXFINISH_TRACE=1 "$@" /home/user/boxfinish-m4-offhead-target/ci-tour/demo-tour certified > /dev/null 2> $T/$tag.err &
  pid=$!
  while kill -0 $pid 2>/dev/null; do
    if grep -q '^\[bf-drive\]' $T/$tag.err 2>/dev/null || [ $(( $(date +%s)-s )) -gt 2400 ]; then sleep 2; kill $pid; break; fi
    sleep 3
  done
  grep '^\[bf-drive\]\|^\[bf-leaf\] box' $T/$tag.err > $T/$tag.sum; rm -f $T/$tag.err; }
# 1. the interval member check (observe), on the probe tree
cd $S/offhead && git checkout -q boxfinish/probe-switch-off
build hull || { echo buildfail-hull > $T/d.end; exit 1; }
O="BOXFINISH_M17=1 BOXFINISH_M16_VALUES=1 BOXFINISH_M22_HULLCHECK=1"
tourfirst h-tour $O BOXFINISH_M16=$T/h-tour.tsv
cd $S/offhead
env BOXFINISH_TRACE=1 $O $H BOXFINISH_M16=$T/h-cut.tsv $S/c.sh offhead nextest run -p editor-core --features test-support m19_tilted_cut --run-ignored all $N > $T/h-cut.out 2>&1
env BOXFINISH_TRACE=1 $O BOXFINISH_M16=$T/h-corpus.tsv timeout 3300 $S/c.sh offhead nextest run -p editor-core --features test-support --no-fail-fast $N > $T/h-corpus.out 2>&1
echo done > $T/hull.end
# 2, 3. wall-roots with the repairs kept, and with the two repairs reverted
for arm in kept rev; do
  br=boxfinish/probe-tmp-wall-roots-kept; [ $arm = rev ] && br=boxfinish/probe-tmp-wall-roots
  cd $S/offhead && git checkout -q $br || { echo checkoutfail-$arm > $T/d.end; exit 1; }
  build $arm || { echo buildfail-$arm > $T/d.end; cd $S/offhead; git checkout -q boxfinish/probe-switch-off; exit 1; }
  tourfirst d-$arm-tour-today
  tourfirst d-$arm-tour-a3 $A3
  cd $S/offhead
  env BOXFINISH_TRACE=1 BOXFINISH_M19_MEMBERS=1 $H BOXFINISH_M20=$T/d-$arm-cut-a3.m20 $A3 $S/c.sh offhead nextest run -p editor-core --features test-support m19_tilted_cut --run-ignored all $N > $T/d-$arm-cut-a3.out 2>&1
  env BOXFINISH_TRACE=1 BOXFINISH_M19_MEMBERS=1 BOXFINISH_M20=$T/d-$arm-corpus-a3.m20 $A3 timeout 3300 $S/c.sh offhead nextest run -p editor-core --features test-support --no-fail-fast $N > $T/d-$arm-corpus-a3.out 2>&1
  echo done > $T/d-$arm.end
done
cd $S/offhead && git checkout -q boxfinish/probe-switch-off
echo done > $T/d.end
