#!/bin/bash
W=/home/user/cad-mut; M=/home/user/cad/analysis/oneround/conic-pair-readers/review3/mutants; A=/home/user/cad-head/analysis/oneround/conic-pair-readers
cd $W
for n in B1-over-reads-the-heights-own-extremes B2-parallel-gate-through-the-belly; do
  git apply $M/$n.patch
  CARGO_TARGET_DIR=/home/user/tgt3-mut cargo build -q -p geom-brep --features test-support --example suspects_t1 > /home/user/r3/bis/$n.build.log 2>&1
  for e in 1e-9 1e-12; do d=/home/user/r3/bis/$n-$e; mkdir -p $d; ( cd $d; CAD_TOLERANCE_EPS=$e /home/user/tgt3-mut/debug/examples/suspects_t1 > t1-$e.jsonl 2> t1.err; python3 $A/suspects/oracle_t1.py t1-$e.jsonl > oracle.txt 2>&1 ) & done; wait
  git apply -R $M/$n.patch
done
echo done > /home/user/r3/bis.done
