# cpu.sh PAIR seed eps
for w in main head; do t=$( { CAD_TOLERANCE_EPS=$3 PAIR=$1 bash -c "TIMEFORMAT=%U; time timeout 280 probe-$w/target/release/r1probe $2 $(($2+1)) >out/cpu-$w-$1-$2-$3.txt" ; } 2>&1 ); o=$(awk -F'\t' '$1=="O"{s+=$5}END{print s}' out/cpu-$w-$1-$2-$3.txt); echo "$1 $2 $3 $w user ${t}s ops-wall ${o}s"; done
