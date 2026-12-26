#!/usr/bin/env bash
# Runs ovoid_probe.rs's cells, three at a time, each stage in its own
# process under its own time limit. Usage:
#   ovoid-grid.sh <ovoid test binary> <out dir> "<bodies>" "<turns>" "<stages>" [limit s] [test]
bin=$1 out=$2 limit=${6:-90} test=${7:-cell}
mkdir -p "$out"
one() {
  f="$out/$test-$1-$2-${3//[:,]/_}.txt"
  t0=$(date +%s.%N)
  OVOID_BODY=$1 OVOID_TURN=$2 OVOID_STAGE=$3 timeout "$limit" \
    "$bin" --exact "$test" --nocapture >"$f" 2>&1
  code=$?
  [ $code = 124 ] && echo "OVER $limit s" >>"$f"
  echo "exit $code, wall $(echo "$(date +%s.%N) - $t0" | bc) s" >>"$f"
}
export -f one; export bin out limit test
for b in $3; do for t in $4; do for s in $5; do echo "$b $t $s"; done; done; done |
  xargs -P "${OVOID_JOBS:-3}" -L 1 bash -c 'one $0 $1 $2'
