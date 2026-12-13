#!/bin/bash
# $1 tree, $2 out
cd "$1"; : > "$2"
for s in 0xbc168ac50543a2b0 0x5eed 0x1 0x2 0x3 0x4 0x5 0x6 0x7 0x8 0x9 0xa 0xb 0xc 0xd 0xe 0xf 0x10 0x11 0x12 0x13 0x14 0xdead 0xbeef 0xc0ffee 0x1234 0x9999 0xabcdef 0x31337 0x777; do
  CAD_FUZZ_SEED=$s cargo nextest run -p geom-brep --profile ci --ignore-default-filter -E 'test(a_circle_of_radius_1500_places_its_roots_within_the_zero_band) | test(no_pose_inside_the_band_is_answered) | test(no_certified_root_of_a_shallow_ladder_crossing_is_placed_past_the_band) | test(an_exact_tangency_is_escalated_at_every_tilt)' 2>&1 | grep -E "^\s+ε |^    ε |FAIL \[" | sort -u | sed "s/^/$s /" >> "$2"
  echo "$s done" >> "$2"
done
