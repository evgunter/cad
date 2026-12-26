#!/bin/bash
# make.sh eps op name case...
eps=$1; op=$2; name=$3; shift 3
out=$(CAD_TOLERANCE_EPS=$eps OP=$op CASE="$*" OUT=f/$name.e$eps.step timeout ${T:-50} ${BIN:-./pr.bin} make --exact --nocapture 2>&1 | grep -a "MADE\|panicked" -A1 | head -3 | tr '\n' ' ' | cut -c1-260)
echo "$name e$eps $op [$*] ${out:-TIMEOUT}"
