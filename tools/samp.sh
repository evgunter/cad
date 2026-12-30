#!/bin/bash
# samp.sh <bin> <test> <first> <gap> <n>: run one test and print every sampled stack's kernel frames
cd /root/work/tree-p/crates/sweep  # the tree the binary was built from
"$1" --exact "$2" --test-threads 1 > "$1.run" 2>&1 & P=$!
sleep "$3"
for i in $(seq "$5"); do gdb -p $P -batch -ex "thread apply all bt 90" 2>/dev/null | grep -oE "in [A-Za-z_<&][^(]*" | grep -E "geom_brep|topo|sweep|geom::" | cut -c1-140 | head -${6:-40}; echo "-- $i"; sleep "$4"; done
wait $P; tail -3 "$1.run"
