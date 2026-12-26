#!/bin/bash
# rd.sh bin eps file
o=$(CAD_TOLERANCE_EPS=$2 FILES=$3 timeout ${T:-240} ./$1.bin readall --exact --nocapture 2>&1 | grep -a "READ\|panicked" -A1 | head -2 | tr '\n' ' ' | sed 's/test readall.*//' | cut -c1-900)
echo "$1 e$2 ${o:-TIMEOUT $3}"
