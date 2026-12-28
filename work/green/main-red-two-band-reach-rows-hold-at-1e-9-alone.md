---
id: main-red-two-band-reach-rows-hold-at-1e-9-alone
kind: issue
title: Main red at ε = 1e-6: two blend band-reach rows state offsets inside that ε's band
status: open
opened: 2026-12-25
priority: P3
cost: E
---


Found by the lane of `coneslope/slope`, which ran the workspace at
`CAD_TOLERANCE_EPS=1e-6`. Both fail the same way on main at `5d31e3967c`,
and neither body has a cone. Both pass at 1e-9 and at 1.37e-12.

| row (`crates/sweep/tests/`) | at ε = 1e-6 |
|---|---|
| `blend_band_reach_oracle.rs:291` `an_island_a_hair_off_its_band_runs_out_of_cells_and_one_across_it_does_not` | `9 µm` into the material says "the floor", and the row wants "the cap" |
| `blend_band_reach_rows.rs:353` `two_boss_feet_meter_each_other_and_say_which_stop_they_met` | two feet that just touch escalate `FaceClearance` at −4.1e-6 m, and the row wants a refusal that names a stop |

At this ε the band runs from 1 µm to 10 µm, so the rows' `9 µm`, `0` and
`10 µm` stand in it or at its edge. The likely fix is to state the
offsets in ε. A PR's CI runs the ε = 1e-6 rows that its diff selects, so a
PR that selects these is red through no fault of its own.

**Done** when both pass at the three ε, or say why one ε has no answer.

2026-12-25, later: with main merged again, the second row passes at 1e-6.
The first is what is left.
