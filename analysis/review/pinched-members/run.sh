#!/usr/bin/env bash
# run.sh <head-stage> <base-stage> <out dir>: the pinched scenes in every order and 859 split scenes, on both builds, compared
set -euo pipefail
cd "$(dirname "$0")"; h=$(realpath "$1"); b=$(realpath "$2"); mkdir -p "$3"; export OUT=$(realpath "$3")
export SEC=1000000 TO=200 J=$(nproc)
for m in pi pj pb sp; do python3 hq.py "$h" "$OUT/n_$m.json" $m; python3 hq.py "$b" "$OUT/m_$m.json" $m; done
for m in pi pj pb; do echo "== $m"; python3 cmppi.py $m; done
echo "== sp"; python3 cmpsp.py
