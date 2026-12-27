cd /tmp/claude-0/s/048966761900/scratchpad
for t in 0.68 0.75 0.65; do echo "== $t"; RB_T2=$t ./gd-lib2 --nocapture rd_rod 2>/dev/null | grep "dropped\|branch"; done; echo DONE
