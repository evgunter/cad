S=/root/.local/share/cad-work/review-12174-scratch; mkdir -p $S/out2; cd $S/out2
# three LABEL bins args
three(){ n=$1; bins=$2; shift 2; for b in $bins; do timeout ${TO:-280} $S/bin/$b "$@" > $n.$b.txt 2>$n.$b.err & done; wait; python3 $S/c3.py $n $bins; }
