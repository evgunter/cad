#!/bin/bash
cd /home/user/cad
export CARGO_PROFILE_DEV_OPT_LEVEL=1
F='test(/wall|wedge|spiric|torus|periodic|curve_onward|onward|run_over/)'
echo "== base"; cargo nextest run -p topo --lib --no-fail-fast -E "$F" 2>&1 | grep -E "FAIL \[|Summary|error\[" 
for m in M1_wedge_advances_true M2_walls_run_no_turn_guard M4_onward_others_apart_dropped M5_onward_later_pieces_unchecked M6_apart_copies_zero_only M7_wedge_reads_without_walls_run M8_runs_on_walls_any_torus; do
  python3 /tmp/claude-0/s/870618001138/scratchpad/mut/muts.py $m apply || continue
  echo "== $m"; cargo nextest run -p topo --lib --no-fail-fast -E "$F" 2>&1 | grep -E "FAIL \[|Summary|error\[|error:" 
  python3 /tmp/claude-0/s/870618001138/scratchpad/mut/muts.py $m revert
done
echo DONE
