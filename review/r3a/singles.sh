#!/bin/bash
S=/tmp/claude-0/s/941033606542/scratchpad
B=$S/target/debug/deps/topo-1afdc48c0cae7c4d
cd $S/wt/crates/topo
mkdir -p $S/singles
for m in mconic mlevel msag marm msameoff mnoguard mreach mfold mS mside mleanband mnocurve mpsi mhull mraw mplace mjoin mjconic mends mg1 mopp; do
  TMP_MUT=$m $B injective:: --skip review_probe_3a 2>&1 | grep -E "^test .* FAILED$|^    [a-z_:]+$" | sed 's/^test //; s/ \.\.\. FAILED//; s/^ *//' | sort -u > $S/singles/$m.txt
done
echo DONE > $S/singles/ALL_DONE
