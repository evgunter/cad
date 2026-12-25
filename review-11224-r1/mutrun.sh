#!/bin/bash
# mutrun.sh <mutant|none> <eps|-> <filters...>
R=~/.local/share/cad-work/r1; m=$1 e=$2; shift 2; cd $R/mut/crates/geom-brep
[ $m != none ] && export R1M=$m; [ $e != - ] && export CAD_TOLERANCE_EPS=$e
s=$SECONDS; timeout 600 $R/gbmut --test-threads=2 "$@" > $R/out/mut-$m-$e.txt 2>&1; echo "$m eps=$e rc=$? $((SECONDS-s))s: $(grep '^test result' $R/out/mut-$m-$e.txt | cut -c1-70) RED: $(grep -E '^test .*FAILED' $R/out/mut-$m-$e.txt | awk '{print $2}' | tr '\n' ' ')" >> $R/out/mutants.log
