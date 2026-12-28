IFS=, read k e s <<< "$1"; KIND=$k EPS=$e S0=$s S1=$((s+1)) timeout 45 nm6/target/release/nodes 2>/dev/null > n7/$k-$e-$s-main.txt || echo "R1F $k $e $s TIMEOUT" > n7/$k-$e-$s-main.txt
