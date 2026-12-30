. /tmp/claude-0/s/495522878039/scratchpad/env.sh; cd $S/bench
one() { KIND=$1 SEED=$2 DRAWS=8 timeout 60 ./b.orig p_edge 2>&1 | grep "EDGE\|BAD" >> log/edges; KIND=$1 SEED=$2 DRAWS=12 timeout 60 ./b.orig fuzz_cleared 2>&1 | grep "^kind\|BAD" >> log/fuzz; }
for seed in $(seq 101 130); do for k in 0 1 2 3; do one $k $seed; done; done
for seed in $(seq 101 106); do one 4 $seed; done
echo done >> log/fuzz
