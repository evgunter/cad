#!/bin/bash
# one round: each parity row alone, serially, main then head
W=~/.local/share/cad-work/review-9222
for tree in "$W/main" /home/user/cad; do
  for row in die_composed die_fillet; do
    cd "$tree"
    s=$(date +%s.%N)
    cargo nextest run -p editor-core -E "test(/the_lanes_record_alike_at_the_nominal_interval::${row}\$/)" 2>&1 | grep -E 'PASS|FAIL|Summary|SIGN|error' 
    e=$(date +%s.%N)
    echo "TIMED tree=$tree row=$row wall=$(echo "$e - $s" | bc)"
  done
done
echo DONE
