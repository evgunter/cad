#!/bin/bash
cd /home/user/readcost-scratch
for k in 1 3 6 12; do ./run.sh kplate 12 $k onnv lean 1 0.05 32; done
for N in 4 16 64; do for rep in 1 2 3; do ./run.sh plate $N 1 onnv lean $rep 0.05 2; done; done
./run.sh plate 16 1 onnv full 1 0.05 2
echo BATCH3-DONE
