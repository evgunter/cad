# fitrun.sh <eps> <factor> <hits> <tag> <limit>
cd /home/user/rec/crates/sweep; B=/home/user/lane-target/release/deps/all-17edfbcc65ec910a; mkdir -p /home/user/log/$4
export CAD_TOLERANCE_EPS=$1 STEP_THETA=0.6 STEP_FACTOR=$2 STEP_LOG=/home/user/log/$4 STEP_STACK=1073741824 RAYON_NUM_THREADS=1 RUST_MIN_STACK=8388608 HITS=$3 OUT=/home/user/log/$4/fit.txt
export SYM=$(nm $B | grep -E ' [tT] ' | grep offset_fit16refine_rounds_at | head -1 | cut -d' ' -f3)
timeout $5 gdb -q -batch -x /home/user/fitgdb3.py --args $B --exact stepcost_rows::a_twisted_loft_is_shelled --nocapture --include-ignored > /home/user/log/$4/gdb.txt 2>&1
