#!/usr/bin/env bash
# run.sh <head-stage> <base-stage> <out dir>: 859 split scenes on both builds, the comparison, and the senses held to the geometry
set -euo pipefail
cd "$(dirname "$0")"; h=$(realpath "$1"); b=$(realpath "$2"); mkdir -p "$3"; export OUT=$(realpath "$3")
SEC=1000000 TO=200 J=$(nproc) python3 hq.py "$h" "$OUT/n_sp.json" sp
SEC=1000000 TO=200 J=$(nproc) python3 hq.py "$b" "$OUT/m_sp.json" sp
python3 cmpsp.py; STAGE=$h python3 truth.py "$OUT/n_sp.json"
