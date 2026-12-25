D=/home/user/revclear-target/debug/deps
[ $1 = main ] && D=/home/user/revclear-base-target/debug/deps
[ $2 = box ] && x=$D/rv_closed_box-075de4d82d031bdb || x=$D/rv_clear_run_rows-92dea4a713398740
out=$(CAD_TOLERANCE_EPS=$4 CAD_FUZZ_SEED=$3 timeout 100 $x --test-threads=1 2>&1); r=$?
[ $r = 0 ] && echo "$1 $2 $4 ok" || { echo "$1 $2 $4 RED seed=$3 rc=$r"; echo "$out" | grep -E "FAILED$|left: Some|panicked" | grep -v "test result" | cut -c1-420 | sed "s/^/DETAIL $1 $2 $4 $3 /"; }
