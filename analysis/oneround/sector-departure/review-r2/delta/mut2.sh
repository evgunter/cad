#!/bin/bash
export CARGO_TARGET_DIR=/home/user/r2-mut-target CARGO_INCREMENTAL=0 CAD_FUZZ_SEED=20261204 CAD_TOLERANCE_EPS=1e-9
mkdir -p /home/user/r2-logs/d/mut
cd /home/user/r2-mut
for m in "$@"; do
  git checkout -q -- .
  python3 /home/user/r2-logs/d/mutants2.py /home/user/r2-mut $m || { echo "APPLYFAIL $m" >> /home/user/r2-logs/d/mut/progress; continue; }
  cargo nextest run -p topo -p geom-brep --profile ci --no-fail-fast --test-threads 3 --status-level fail --final-status-level fail > /home/user/r2-logs/d/mut/$m.log 2>&1
  echo "done $m: $(grep 'Summary\|error: could not compile' /home/user/r2-logs/d/mut/$m.log | head -1)" >> /home/user/r2-logs/d/mut/progress
done
git checkout -q -- .
echo MUTDONE >> /home/user/r2-logs/d/mut/progress
