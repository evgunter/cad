cd ~/.local/share/cad-work/r1; w=$1 k=$2 e=$3 a=$4 b=$5
d=probe-arms; [ $w = new ] && d=probe-arms4
timeout 170 $d/target/release/arms $k $e $a $b > res4/$w-$k-$e-$a.txt 2>&1 || echo "CUT $k $e $a" >> res4/$w-$k-$e-$a.txt
