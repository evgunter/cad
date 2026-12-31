#!/bin/bash
# samptop.sh <bin> <test> <first s> <n>: innermost 6 frames of n samples
cd /root/work/tree-b/crates/${CR:-sweep}
"$1" --exact "$2" --test-threads 1 > "$1.run" 2>&1 & P=$!
sleep "$3"
for i in $(seq "$4"); do gdb -p $P -batch -ex "thread apply all bt 7" 2>/dev/null | grep -E '^#' | grep -vE 'futex|syscall|pthread|std::' | sed -E 's/^#([0-9]+) +(0x[0-9a-f]+ in )?/\1 /; s/ \(.*//' | cut -c1-110 | head -7; echo "--"; done
kill $P
