#!/bin/bash
# one.sh TAG ENV... : run one notch/slot ask under a 10 GB cap, record peak RSS
D=~/.local/share/cad-work/moving-corner; tag=$1; shift; bin=$1; shift; test=$1; shift
( ulimit -v 10000000; exec env RUST_MIN_STACK=8388608 CAD_DOCBOX_OUT=$D/docbox-$tag.log "$@" timeout 240 $bin --exact $test --nocapture ) > $D/one-$tag.out 2>&1 &
pid=$!; peak=0
while kill -0 $pid 2>/dev/null; do
  for c in $(pgrep -P $pid) $pid; do r=$(awk '/VmHWM/{print $2}' /proc/$c/status 2>/dev/null); [ -n "$r" ] && [ "$r" -gt "$peak" ] && peak=$r; done
  sleep 0.5
done
wait $pid; rc=$?
echo "$tag rc=$rc peakKB=$peak" >> $D/one.log
grep -E "^(NOTCH|SLOT|RECEIPT|COUNTS)" $D/one-$tag.out | sed "s/^/$tag\t/" >> $D/results.tsv
