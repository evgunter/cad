#!/bin/bash
cd /home/user/cad
export CARGO_PROFILE_DEV_OPT_LEVEL=1
F='test(/injective::/)'
for m in M2_walls_run_no_turn_guard M4_onward_others_apart_dropped M6_apart_copies_zero_only; do
  python3 /tmp/claude-0/s/870618001138/scratchpad/mut/muts.py $m apply || continue
  echo "== $m"; cargo nextest run -p topo --lib --no-fail-fast -E "$F" 2>&1 | grep -E "FAIL \[|Summary|error\[|error:" 
  python3 /tmp/claude-0/s/870618001138/scratchpad/mut/muts.py $m revert
done
echo DONE
