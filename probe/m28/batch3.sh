#!/bin/bash
cd /home/user/readcost-scratch
for N in 4 16 64; do for rep in 1 2 3; do ./run.sh plate $N 1 onnv lean $rep 0.05 2; done; done
./run.sh plate 16 1 onnv full 1 0.05 2
echo BATCH3-DONE
