#!/bin/bash
cd /home/user/readcost-scratch
for N in 4 16 64; do
 for doc in plate chain; do
  for rep in 1 2 3; do
   for arm in off on; do ./run.sh $doc $N 1 $arm lean $rep 0.05 2; done
  done
  ./run.sh $doc $N 1 on full 1 0.05 2
  [ $N != 64 ] && ./run.sh $doc $N 1 all lean 1 0.05 2
 done
done
echo BATCH1-DONE
