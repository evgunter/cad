#!/bin/bash
cd ~/.local/share/cad-work/review-cone-held; t=$1
for e in 1e-9 1e-6 1.37e-12; do
 ONLY=file/ EFFORT=1 timeout 900 scratch/run.sh $t $e -file
 ONLY=sfr EFFORT=1 timeout 300 scratch/run.sh $t $e -sfr
done
for e in 1e-6 1.37e-12; do for o in rev fillet/ chamfer/ loft draft shell mirror move/ split; do ONLY=$o SKIP=offset,bool EFFORT=1 timeout 500 scratch/run.sh $t $e -g_${o%/}; done
 ONLY=bool SKIP=/wide,cone2 EFFORT=1 timeout 1500 scratch/run.sh $t $e -bool; done
echo BATCHDONE > logs/batch-$t
