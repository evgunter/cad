#!/bin/bash
cd /home/user/readcost-scratch
for rep in 1 2 3; do for arm in off m17 vals on1 onnv on; do ./run.sh plate 16 1 $arm lean $rep 0.05 1; done; done
for N in 4 16 64; do
  for rep in 1 2 3; do for arm in off on; do ./run.sh chain $N 1 $arm lean $rep 0.001 2; done; done
  ./run.sh chain $N 1 on full 1 0.001 2
done
for k in 1 3 6 12; do
  ./run.sh kplate 12 $k off lean 1 0.05 32
  ./run.sh kplate 12 $k on lean 1 0.05 32
  ./run.sh kplate 12 $k on full 1 0.05 4
done
echo BATCH2-DONE
