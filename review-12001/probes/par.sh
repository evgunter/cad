#!/bin/bash
# par.sh tag test parts ; env passes through
S=/tmp/claude-0/s/048966761900/scratchpad; cd ~/.local/share/cad-work/review-d/crates/sweep
for p in $(seq 0 $(($3-1))); do RB_OF=$3 RB_PART=$p timeout ${T:-500} $S/rgb $2 --nocapture > $S/$1.$p.log 2>&1 & done; wait
cat $S/$1.[0-9]*.log | grep -E "^ +[0-9]+ [a-z]" | awk '{n=$1;$1="";a[$0]+=n} END{for(k in a) printf "%6d%s\n",a[k],k}' | sort -k2 | cut -c1-190
