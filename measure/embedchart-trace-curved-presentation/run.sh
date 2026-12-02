# usage: run.sh <crate> <mode base|probe> <test>...   (BIN overrides the binary)
crate=$1; mode=$2; shift 2
L=/tmp/claude-0/-home-user-cad/7a96fb9a-dd6a-57b2-bd66-ebb3fedfb1ea/scratchpad/logs
bin=${BIN:-/tmp/claude-0/-home-user-cad/7a96fb9a-dd6a-57b2-bd66-ebb3fedfb1ea/scratchpad/bin/sweep-v1}
tag=${TAG:-}
cd /home/user/cad/crates/$crate
export TMP_GATE=1
[ "$mode" = probe ] && export TMP_CVP=1
for t in "$@"; do
  out=$L/$mode$tag.$(echo $t | tr ':' '_').log
  s=$(date +%s)
  timeout 1500 $bin --exact "$t" --nocapture --test-threads=1 > $out 2>&1
  echo "$mode$tag $crate $t rc=$? $(( $(date +%s) - s ))s" >> $L/runs.txt
done
