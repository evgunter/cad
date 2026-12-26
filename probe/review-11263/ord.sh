S=/tmp/claude-0/s/412461550215/scratchpad; export RUST_MIN_STACK=8388608
for i in 24 48 72 96 120; do for f in arcplug holes corners; do timeout 200 $S/rh-ord $f $i $((i+24)) 4 > $S/ord/$f.$i 2>/dev/null || echo rc $f $i; done; done; 
for i in 0 1 2 4 5 6 7 9 10 11 12 14 15 16 17 19 20 21 22 24; do timeout 120 $S/rh-ord tubes $i $((i+1)) 6 > $S/ord/tubes.$i 2>/dev/null || echo rc tubes $i; done; echo ORDDONE
