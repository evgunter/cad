#!/bin/bash
cd /home/user/cad
source /home/user/review-target/env.sh
for m in none second_bare; do
  L=/home/user/review-target/e-$m.log; : > $L
  [ $m != none ] && python3 /home/user/review-target/mut/mutants.py $m >> $L 2>&1
  cargo nextest run -p editor-core --no-fail-fast --success-output never --failure-output final -E 'test(/clearance/) | test(/m10_5/) | test(/vessel_cavity/) | test(/self_intersect/)' >> $L 2>&1
  echo "EXIT $?" >> $L
  git checkout -q -- crates/editor-core/src
done
