#!/bin/bash
# Each planted switch over the new module, the golden and the radials.
# $1: the profile `all` test binary built from fault.patch.
bin=$1; cd "$(dirname "$0")/../fault/crates/profile"
for f in "" line gap arc-resets arc-main arm round-other line,gap,arc-main; do
  echo "== PLANT=$f"; PLANT=$f "$bin" an_outlines_rounding fillet_stored_tangency a_recorded_radial fillet_run_fit 2>&1 | grep -E "FAILED$|^test result|0x[0-9a-f]{4}_?[0-9a-f]" | cut -c1-200
done
