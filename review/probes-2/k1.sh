S=/tmp/j4; cd $S/h2/crates/profile
CAD_FUZZ_SEED=$1 CAD_TOLERANCE_EPS=$2 $S/ptests2 plane_differential::$3 > $S/k.$1.$2.$3 2>&1 && { echo "ok $2 $3" >> $S/k.log; rm $S/k.$1.$2.$3; } || echo "FAIL $1 $2 $3" >> $S/k.log
