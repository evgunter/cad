#!/bin/bash
# run1.sh <binary> <cratedir> <test> <tag> [pass]
S=/tmp/claude-0/s/759097838958/scratchpad; L=$S/logs/$4; mkdir -p $L; rm -f $L/*
cd $2
export NEXTEST_TEST_NAME=$3 RUST_MIN_STACK=8388608 CAD_GATE_LOG=$L/gate.tsv CAD_BODY_DUMP=$L/body.txt CAD_CORNER_LOG=$L/corners.tsv
[ -n "$5" ] && export CAD_GATE_PASS=1
s=$(date +%s.%N); timeout ${TMO:-900} $1 --exact "$3" --nocapture > $L/out.txt 2>&1; rc=$?
echo "$4 rc=$rc t=$(echo "$(date +%s.%N)-$s"|bc) findings=$(wc -l < $L/gate.tsv 2>/dev/null)" | tee $L/done
