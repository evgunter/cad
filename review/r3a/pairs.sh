#!/bin/bash
S=/tmp/claude-0/s/941033606542/scratchpad
B=$S/target/debug/deps/topo-1afdc48c0cae7c4d
cd $S/wt/crates/topo
M=(mconic mlevel msag marm msameoff mnoguard mreach mfold mS mside mleanband mnocurve mpsi mhull mraw mplace mjoin mjconic mends mg1 mopp)
ROWS=$(cat $S/union.txt)
: > $S/pairs.txt
for ((i=0;i<${#M[@]};i++)); do for ((j=i+1;j<${#M[@]};j++)); do
  n=$(TMP_MUT=${M[i]},${M[j]} $B --exact $ROWS 2>&1 | grep -c "\.\.\. FAILED$")
  echo "${M[i]},${M[j]} $n" >> $S/pairs.txt
done; done
echo DONE >> $S/pairs.txt
