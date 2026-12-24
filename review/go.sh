#!/bin/bash
# go.sh <variant> <lo> <hi>  : one seed per process, 400 s cap each
for i in $(seq $2 $3); do timeout 400 /tmp/t/tgt-$1/release/probe $i $((i+1)) >> /tmp/t/out/$1-$2.txt 2>> /tmp/t/out/$1-$2.err || echo "$i KILLED/$?" >> /tmp/t/out/$1-$2.txt; done
