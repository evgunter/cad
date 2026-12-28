IFS=, read k e a b m <<< "$1"; P=nh6; [ $m = main ] && P=nm6
for s in $(seq $a $((b-1))); do R1C=1 R1M=$m KIND=$k EPS=$e S0=$s S1=$((s+1)) timeout 8 ./$P/target/release/nodes 2>&1 || echo "R1F $k $e $s TIMEOUT"; done > n/$k-$e-$a-$m.txt
