#!/usr/bin/env bash
# run.sh <head-stage> <base-stage> <out dir> [module ...]: every scene on both builds, then the comparison.
# A stage is a directory with a built pncad.so (README).
set -euo pipefail
cd "$(dirname "$0")"; h=$(realpath "$1"); b=$(realpath "$2"); mkdir -p "$3"; o=$(realpath "$3"); shift 3
for m in "${@:-q1 q2 q3 q4 q5 q6 q7 q8}"; do for m in $m; do
  SEC=100000 TO=150 J=$(nproc) python3 hq.py "$h" "$o/h_$m.json" "$m"
  SEC=100000 TO=150 J=$(nproc) python3 hq.py "$b" "$o/b_$m.json" "$m"
  python3 cmpj.py "$m" 200 "$o"
done; done
