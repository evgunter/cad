cd $1; mkdir -p v; r(){ for k in 0 1 2 3; do CAD_TOLERANCE_EPS=$3 PROBE_FILE=$2.txt PROBE_SHARD=$k/4 timeout 1200 ./zz-$1 > v/o-$1-$2-$k.txt 2>&1 & done; wait; echo "$2 $1 $(date +%T)" >> v/fin; }
PROBE_FILE=s1.txt timeout 300 ./zz-N > v/o-N-s1-0.txt 2>&1
r N f8 1e-9; r M f8 1e-9; r N f2 1e-9; r N f1 1e-9; r N f4 1e-9; r N f3 1e-9; echo F >> v/fin; r N f5 1e-9; r N f6 1e-6; r N f7 2e-12; r N g6 1e-9; r N g10 1e-9; echo ALL >> v/fin
