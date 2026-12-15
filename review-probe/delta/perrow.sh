#!/bin/bash
# args: binid testname k outroot
bin=$(grep "^$1 " /home/user/rv-scratch/bins.txt | cut -d' ' -f2)
d="$4/$(echo "$1 $2" | md5sum | cut -c1-10)_$3"
mkdir -p "$d"
cd /home/user/rv-head/crates/$(echo "$1" | sed "s/::.*//")
REVIEW_PROBE_DIR="$d" REVIEW_DROP="$3" NEXTEST_BINARY_ID="$1" NEXTEST_TEST_NAME="$2" timeout 300 "$bin" --exact "$2" --include-ignored > "$d/out.txt" 2>&1
echo "$?" > "$d/rc"
