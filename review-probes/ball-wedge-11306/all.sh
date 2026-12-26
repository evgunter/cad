S=$1; cd $S
for g in g6 g1 g5 g8 g7 g4 g3 g2; do for w in H M; do for k in 0 1 2 3; do PROBE_FILE=$g.txt PROBE_SHARD=$k/4 timeout 1500 ./zz-$w > n/o-$w-$g-$k.txt 2>&1 & done; wait; echo "$g $w $(date +%T)" >> n/fin; done; done
for w in H M; do for k in 0 1 2 3; do CAD_TOLERANCE_EPS=1e-6 PROBE_FILE=g9.txt PROBE_SHARD=$k/4 timeout 1500 ./zz-$w > n/o-$w-g9-$k.txt 2>&1 & done; wait; echo "g9 $w" >> n/fin; done
echo ALL >> n/fin
