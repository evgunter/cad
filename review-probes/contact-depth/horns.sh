# hs.sh <bin tag> <pairs> <scales...>: horns of several sizes about the depth of 1 eps
b=$1; p=$2; shift 2; export GS=-0.9,-1.1,-1.25,-2,-5 PAIRS=$p POSES=1 B=$b
for sc in "$@"; do for k in 0.05 0.2; do for g in -0.5 -0.9 -1.1 -1.25 -1.5 -2 -3 -5 -10 -100 0 3 12; do echo "$sc horn$k $g"; done; done; done | xargs -P ${P:-3} -L1 bash -c 'SC=$0 timeout 600 $S/$B "$1:g=$2" > "$S/sc/$B.$PAIRS.$0.$1.$2" 2> "$S/sc/$B.$PAIRS.$0.$1.$2.t" || echo "TIMEOUT $0 $1 $2"'
echo HSDONE
