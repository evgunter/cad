#!/bin/bash
S=/root/.local/share/cad-work/boxfinish-m4; T=$S/tr22
( while [ ! -f $T/m26c.end ]; do
    for p in $(pgrep -f "deps/all-.*--exact"); do
      e=$(ps -o etimes= -p $p 2>/dev/null | tr -d ' ')
      if [ -n "$e" ] && [ "$e" -gt 600 ]; then echo "$(date +%T) $e $(ps -o args= -p $p | sed 's/.*--exact //')" >> $T/watchdog.log; kill $p; fi
    done; sleep 20; done ) &
N="--failure-output never --success-output never"
O="BOXFINISH_M17=1 BOXFINISH_M16_VALUES=1"
H=BOXFINISH_M19_HALVES=0.05,0.1,0.2,0.4
cd $S/offhead
$S/c.sh offhead nextest run -p editor-core --features test-support --no-run > $T/m26c-build-ec.log 2>&1 || { echo buildfail-ec > $T/m26c.end; exit 1; }
cd $S/offhead/demos/tour && $S/c.sh offhead build --profile ci-tour > $T/m26c-build-tour.log 2>&1 || { echo buildfail-tour > $T/m26c.end; exit 1; }
tourfirst(){ tag=$1; shift
  cd $S/offhead/demos/tour; s=$(date +%s)
  env BOXFINISH_TRACE=1 "$@" /home/user/boxfinish-m4-offhead-target/ci-tour/demo-tour certified > /dev/null 2> $T/$tag.err &
  pid=$!
  while kill -0 $pid 2>/dev/null; do
    if grep -q '^\[bf-drive\]' $T/$tag.err 2>/dev/null || [ $(( $(date +%s)-s )) -gt 1500 ]; then sleep 2; kill $pid; break; fi
    sleep 3
  done
  grep '^\[bf-drive\]\|^\[bf-leaf\] box' $T/$tag.err > $T/$tag.sum; : > $T/$tag.err; }
ec(){ tag=$1; shift; cd $S/offhead; env BOXFINISH_TRACE=1 BOXFINISH_M20=$T/$tag.m20 "$@" > $T/$tag.out 2>&1; }
for arm in on off; do
  X=; [ $arm = off ] && X=BOXFINISH_M26_TIEROFF=1
  tourfirst c-$arm-tour BOXFINISH_M20=$T/c-$arm-tour.m20 $X
  ec c-$arm-cut $H $X $S/c.sh offhead nextest run -p editor-core --features test-support m19_tilted_cut --run-ignored all $N
  echo done > $T/m26c-$arm-cut.end
  ec c-$arm-corpus $X timeout 3000 $S/c.sh offhead nextest run -p editor-core --features test-support --no-fail-fast $N
  echo done > $T/m26c-$arm.end
done
ec c-meas $O BOXFINISH_M19_MEMBERS=1 BOXFINISH_M16=$T/c-meas.tsv $S/c.sh offhead nextest run -p editor-core --features test-support --no-fail-fast $N -E 'test(~m10_4) | test(~m10_6) | test(~m10_10) | test(~stackup) | test(~sym_9) | test(~m10_sym) | test(~round_face) | test(~m10_fixture)'
echo done > $T/m26c.end
