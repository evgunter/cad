#!/bin/bash
# NEVER MERGE. run.sh PART [k/n]   PART: p0 p1 p2 p3 p4 p5.  TREES names the two trees (bin.$t, /home/user/$t); k/n takes every n-th case.
# A part resumes: a case with a result is not run again. W is the workers, CAP the seconds a case.
O=/home/user/swp-out; cd $O; export VM=${VM:-4600000} ZZ_LEAVES=${ZZ_LEAVES:-1} ZZ_DEPTH=0 RUST_MIN_STACK=8388608 CAD_TOLERANCE_EPS=1e-9 TREES=${TREES:-batA,batB}
P=$1; K=${2:-1/1}; W=${W:-3}; CAP=${CAP:-120}
go() { # dir set widths list
  mapfile -t C < <(awk -v k=${K%/*} -v n=${K#*/} 'NF&&(NR-1)%n==k-1' bat/$4); [ ${#C[@]} -gt 0 ] && ZZ_SET=$2 ZZ_W=$3 python3 dbatch.py bat-$1 $W $CAP 8 "${C[@]}"; }
case $P in
p0) CAP=400; go p0 wide 1e-4 p0-w4.txt; go p0 wide 1e-5,1e-6,1e-7 p0-tubes.txt; go p0 every "" p0-lofts.txt;;
p1) go p1 every "" certs-narrow.txt;;
p2) go p2 wide 1e-4 certs-1e-4.txt;;
p3) go p3 every "" p3.txt;;
p4) go p4 wide 1e-4 p4.txt;;
p5) mapfile -t C < <(awk -v k=${K%/*} -v n=${K#*/} 'NF&&(NR-1)%n==k-1' bat/prim54.txt); for w in 1e-3 1e-6; do ZZ_W=$w python3 pbatch.py bat-p5-$w $W $CAP 1 "${C[@]}"; done;;
esac; echo "PART $P $K DONE"
