cd /tmp/claude-0/s/048966761900/scratchpad
for t in "0.6 0" "0 0.6" "3.0 3.0" "5.0 5.9" "2 4.5"; do set -- $t; echo "== $t"; RB_T1=$1 RB_T2=$2 ./gd-lib2 --nocapture rd_rod 2>/dev/null | grep "dropped\|branch"; done; echo DONE
