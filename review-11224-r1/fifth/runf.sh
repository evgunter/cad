IFS=, read k e a b m amp <<< "$1"
R1C=1 R1M=$m KIND=$k EPS=$e S0=$a S1=$b AMP=$amp timeout 100 $B > f/$k-$e-$a-$m-$amp.txt 2>&1 || echo "timeout $1"
