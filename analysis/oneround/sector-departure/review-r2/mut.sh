#!/bin/bash
export CARGO_TARGET_DIR=/home/user/r2-mut-target CARGO_INCREMENTAL=0
cd /home/user/r2-mut
for m in "$@"; do
  git checkout -q -- .
  python3 /home/user/r2-logs/mutants.py /home/user/r2-mut $m > /home/user/r2-logs/mut/$m.apply 2>&1 || { echo "APPLYFAIL $m" >> /home/user/r2-logs/mut/progress; continue; }
  cargo nextest run -p topo -p geom-brep --profile ci --no-fail-fast --test-threads 3 --status-level fail --final-status-level fail -E 'not test(review_r2)' > /home/user/r2-logs/mut/$m.log 2>&1
  echo "done $m: $(grep -c '^\s*FAIL\|^\s*SIGABRT\|^\s*SIGSEGV' /home/user/r2-logs/mut/$m.log) fail-lines; $(grep 'Summary\|error: could not compile' /home/user/r2-logs/mut/$m.log | head -1)" >> /home/user/r2-logs/mut/progress
done
git checkout -q -- .
echo MUTDONE >> /home/user/r2-logs/mut/progress
