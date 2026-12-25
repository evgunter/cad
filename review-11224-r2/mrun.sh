#!/bin/bash
# mrun.sh <eps> <near?> <first> <step> <count> <families...>
e=$1 nr=$2 f=$3 st=$4 c=$5; shift 5; mkdir -p mo; [ $nr = - ] && nr=
export CAD_TOLERANCE_EPS=$e
for fam in $@; do for i in $(seq 0 $((c-1))); do for p in main head; do echo $p $fam $((f+i*st)); done; done; done | xargs -P 4 -L1 bash -c 'timeout 250 ./m-$0/target/release/mini $1 $2 '$st' '$nr' > mo/$0.$1.'$e'.'${nr:-gen}'.$2 2>/dev/null'
