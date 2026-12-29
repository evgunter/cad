#!/usr/bin/env bash
# run.sh <head-stage> <base-stage> <out dir>
set -euo pipefail
cd "$(dirname "$0")"; h=$(realpath "$1"); b=$(realpath "$2"); mkdir -p "$3"; o=$(realpath "$3"); export SEC=1000000 TO=400 J=$(nproc)
python3 hq.py "$h" "$o/n_bw.json" bw; python3 hq.py "$b" "$o/m_bw.json" bw; python3 cmpbw.py "$o" 40
