IFS=, read w k e a b m amp <<< "$1"
if [ $w = n ]; then
 B=t7/release/nodes; [ $m = main ] && B=nm6/target/release/nodes
 for s in $(seq $a $((b-1))); do KIND=$k EPS=$e S0=$s S1=$((s+1)) timeout 20 ./$B 2>/dev/null || echo "R1F $k $e $s TIMEOUT"; done > n7/$k-$e-$a-$m.txt
else KIND=$k EPS=$e S0=$a S1=$b AMP=$amp timeout 300 ./t7/release/fields > fo7/$k-$e-$a-none-$amp.txt 2>/dev/null || echo "timeout $1"; fi
