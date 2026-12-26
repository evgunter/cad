S=$1; cd $S
r(){ g=$1; e=$2; for w in H M; do for k in 0 1 2 3; do CAD_TOLERANCE_EPS=$e PROBE_FILE=$g.txt PROBE_SHARD=$k/4 timeout 1200 ./zz-$w > n/o-$w-$g-$k.txt 2>&1 & done; wait; echo "$g $w $(date +%T)" >> n/fin; done; }
r f1 1e-9; r f2 1e-9; r f3 1e-9; r f4 1e-9; r f5 1e-9; r f6 1e-6; r f7 2e-12; echo F >> n/fin
for g in g5 g6 g8 g10 g11 g4 g1 g3 g2; do r $g 1e-9; done; echo ALL >> n/fin
