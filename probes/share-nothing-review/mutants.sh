#!/bin/bash
S=/home/user/.local/share/cad-work/share-nothing-review
F='(package(topo) & test(/window|cover::/)) | test(/band_turn_overrun_fillet_model/)'
for m in old noslack allkinds noclose noclose-deep; do $S/run.sh mut-$m default "$F" RSN_MUTANT=$m RSN_OUT=$S/topo-$m.txt; done
for c in 0.1 0.04 0.001 0.000001; do
  $S/run.sh mut-hi-$c default "$F" RSN_SHORT_HI=$c RSN_OUT=$S/topo-hi-$c.txt
  $S/run.sh mut-lo-$c default "$F" RSN_SHORT_LO=$c RSN_OUT=$S/topo-lo-$c.txt
done
echo done > $S/mutants.done
