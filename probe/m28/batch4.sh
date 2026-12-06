#!/bin/bash
cd /home/user/readcost-scratch
for rep in 1 2 3; do ./run.sh plate 4 1 sel lean $rep 0.05 2; done
for rep in 1 2 3; do ./run.sh plate 16 1 sel lean $rep 0.05 2; done
./run.sh plate 64 1 sel lean 1 0.05 1
./run.sh kplate 12 12 sel lean 1 0.05 4
./run.sh kplate 12 12 onnv lean 1 0.05 4
echo BATCH4-DONE
