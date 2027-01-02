#!/bin/bash
# run.sh <bin prefix> <eps>
cd /tmp/claude-0/s/634767272870/scratchpad/rv12440; export CAD_TOLERANCE_EPS=$2; t=$1; e=$2
bin/${t}_solids 1 150 asis sunk > out/$t.$e.asis.sunk.jsonl
bin/${t}_solids 2 50 asis clear > out/$t.$e.asis.clear.jsonl
for f in x z; do bin/${t}_solids 3 30 $f sunk > out/$t.$e.$f.sunk.jsonl; bin/${t}_solids 4 15 $f clear > out/$t.$e.$f.clear.jsonl; done
bin/${t}_solids 5 60 rand sunk > out/$t.$e.rand.sunk.jsonl
bin/${t}_solids 6 20 rand clear > out/$t.$e.rand.clear.jsonl
for f in y rand; do bin/${t}_door 7 3000 $f > out/$t.$e.$f.txt; done
echo done > out/$t.$e.done
