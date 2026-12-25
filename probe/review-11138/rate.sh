# tree seed eps
b=$1; [ $b = head ] && x=/home/user/revclear-target/debug/deps/rv_closed_box-075de4d82d031bdb || x=/home/user/revclear-base-target/debug/deps/rv_closed_box-075de4d82d031bdb
CAD_TOLERANCE_EPS=$3 CAD_FUZZ_SEED=$2 timeout 60 $x --test-threads=1 2>&1 | grep -E "FAILED$|left: Some" | grep -v "test result" | cut -c1-420 | sed "s/^/$b $3 seed=$2 /"
