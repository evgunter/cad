k=$1 e=$2 o=$3 a=$4 b=$5
if [ $o = off ]; then export ARMSOFF=1; fi
export SHOW=1
timeout 60 target/release/arms $k $e $a $b > res/$k-$e-$o-$a.txt 2>&1 || echo "    1 timed-out chunk" >> res/$k-$e-$o-$a.txt
