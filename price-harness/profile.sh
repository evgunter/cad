#!/usr/bin/env bash
# profile.sh <binary> <case> <samples> <out>: gdb stack samples of one drive repeated.
# A sample took 15 to 20 s here, on a 1 GB binary.
set -uo pipefail
export ZZ_DOCS="${ZZ_DOCS:-$(cd "$(dirname "$0")" && pwd)/docs}"
ZZ_REPEAT=400 ZZ_CASE="$2" "$1" >/dev/null 2>&1 & p=$!
: > "$4"; sleep 5
for ((n = 0; n < $3; n++)); do kill -0 $p 2>/dev/null || break
 echo SAMPLE >> "$4"
 timeout 60 gdb -p $p -batch -nx -ex 'set debuginfod enabled off' -ex 'thread apply all bt' 2>/dev/null | grep '^#' | sed -E 's/^#[0-9]+ +(0x[0-9a-f]+ in )?//; s/ \(.*//' >> "$4"
 sleep 0.$((RANDOM % 9 + 1)); done
kill $p; wait $p 2>/dev/null || true
