---
id: two-blend-reach-rows-are-red-at-an-eps-of-1e-6
kind: issue
title: Two rows of the blend reach's stop are red at an ε of 1e-6
status: open
opened: 2026-12-25
priority: P4
cost: E
---

Red at `CAD_TOLERANCE_EPS=1e-6` on main at `39ec918e1e`, and green at 1e-9:

- `crates/sweep/tests/blend_band_reach_oracle.rs`,
  `an_island_a_hair_off_its_band_runs_out_of_cells_and_one_across_it_does_not`:
  9e-6 deep in the band, it expects "the cap" and is told "the floor".
- `crates/sweep/tests/blend_band_reach_rows.rs`,
  `two_boss_feet_meter_each_other_and_say_which_stop_they_met`: at gap 0 it
  expects "the cap", and the request escalates (`FaceClearance`, a margin of
  -4.1e-6 between ε and 10ε).

Both state their depths as fixed lengths. At 1e-6 a depth of a few
micrometres lies in the undecided band, where the walk is told something
else. Not looked into: whether the answers at 1e-6 are right and only the
rows need their depths stated in ε. Seen while counting spline faces for
unit 4 of `a-mean-width-or-thickness-is-not-a-distance-margin`.
