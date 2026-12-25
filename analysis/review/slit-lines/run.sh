#!/bin/bash
# r.sh <name> [eps] [cap] : main (RFAULT=100) and head of ${W:-/tmp/w}/<name>.txt
B=${BIN:-${W:-/tmp/w}/probe1}; n=$1; e=${2:-1e-9}; c=${3:-24}; cd ${TREE:-.}/crates/editor-core
for t in ${T:-main head}; do f=0; [ $t = main ] && f=100; [ "$t" -gt 0 ] 2>/dev/null && f=$t
RFAULT=$f SHAPES=${W:-/tmp/w}/$n.txt OUT=${W:-/tmp/w}/$n.$t.$e.out CAP=$c JOBS=${J:-4} CAD_TOLERANCE_EPS=$e timeout ${TO:-600} $B > ${W:-/tmp/w}/$n.$t.$e.log 2>&1 || echo "fail $t"; done
