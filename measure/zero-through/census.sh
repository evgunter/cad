#!/bin/bash
# The census door over 8142's census set (the 90 tests that emitted TMPGATE in its composed census),
# one binary: TMP_MUT=nothrough is main's reading (no side through the vertex read), none is this head.
cd "$(dirname "$0")/../.."
export CARGO_TARGET_DIR=${CARGO_TARGET_DIR:-/home/user/zt-mtarget}
F=$(sed 's/.*/test(=&)/' measure/zero-through/census-tests.txt | paste -sd'|' | sed 's/|/ | /g')
for m in "$@"; do
  s=$(date +%s.%N)
  TMP_MUT=$m TMP_GATE=1 TMP_TIED=1 TMP_ARM=1 cargo nextest run -j 3 -p sweep --test all --no-capture --no-fail-fast -E "$F" > measure/zero-through/census-$m.log 2>&1
  echo "$m $(echo "$(date +%s.%N) - $s" | bc) s" >> measure/zero-through/census-times.txt
done
echo DONE >> measure/zero-through/census-times.txt
