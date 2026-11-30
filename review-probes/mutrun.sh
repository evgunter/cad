#!/bin/bash
# usage: mutrun.sh m1 m2 ...  (sequential; restores tree after each); "none" = unmutated
cd /home/user/cad
for m in "$@"; do
  L=/home/user/review-target/d-$m.log
  if [ "$m" != none ]; then python3 /home/user/review-target/mut/mutants.py $m > $L 2>&1 || { echo "EXIT apply-failed" >> $L; continue; }; else : > $L; fi
  date >> $L
  source /home/user/review-target/env.sh
  cargo nextest run -p topo -p sweep -p geom-brep --features sweep/test-support --no-fail-fast --success-output never --failure-output final -E "$FILTER" >> $L 2>&1
  echo "EXIT $?" >> $L
  date >> $L
  git checkout -q -- crates/topo/src crates/geom-brep/src crates/editor-core/src
done
echo ALLDONE >> /home/user/review-target/d-done.flag
