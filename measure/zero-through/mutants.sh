#!/bin/bash
# Each mutant singly and every pair of them, over the vertex arm's guard rows (topo `injective::tied_rows`).
# Prints, per mutant set, the rows that go red.
cd "$(dirname "$0")/../.."
export CARGO_TARGET_DIR=${CARGO_TARGET_DIR:-/home/user/zt-mtarget}
M=(place slopemid onehalf beforeonly hull toward lotoward anylo vlever slope opp parts throughon sideon nowhole)
run() {
  local red
  red=$(TMP_MUT="$1" cargo nextest run -p topo --lib --no-fail-fast -E 'test(/tied_rows/) | test(/zero_of_reads_a_shared_vertex_on_one_clips_side_through_it/)' 2>&1 | grep -E '^\s+FAIL' | sed -E 's/.*::([a-z_0-9]+)[^a-z_0-9]*$/\1/' | sort -u | tr '\n' ' ')
  echo "$1: ${red:-(none)}"
}
run none
for a in "${M[@]}"; do run "$a"; done
for ((i=0;i<${#M[@]};i++)); do for ((j=i+1;j<${#M[@]};j++)); do run "${M[i]},${M[j]}"; done; done
