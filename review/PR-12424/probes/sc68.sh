set -- $1
echo "$1 $2 $3 $(R_OFF=$2 R_DEP=$3 CAD_TOLERANCE_EPS=1.37e-12 timeout 300 $S/cube-$1 kc 68 1 1 0 2 | cut -d'|' -f2 | cut -c1-90)" >> $S/out/sc68.txt
