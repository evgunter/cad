#!/bin/bash
# par.sh tag test ; RB_*, CAD_TOLERANCE_EPS pass through; 3 parts
P=/tmp/claude-0/s/048966761900/scratchpad/probes-d/i; cd /root/.local/share/cad-work/review-d/crates/sweep
for p in 0 1 2; do RB_OF=3 RB_PART=$p timeout ${T:-110} $P/../../rib --exact $2 --nocapture > $P/$1.$p.log 2>&1 & done; wait
grep -hE "^ +[0-9]+ [ a-zA-Z]" $P/$1.[012].log | awk '{n=$1;$1="";a[$0]+=n} END{for(k in a) printf "%6d%s\n",a[k],k}' | sort -k2 | cut -c1-170
grep -hE "^(WRONG|SUM|ONLY|INVALID|FLIP|PANIC|SLOW|TIME|both build, D|UNMEAS|BUILD)" $P/$1.[012].log | cut -c1-330 | head -40
