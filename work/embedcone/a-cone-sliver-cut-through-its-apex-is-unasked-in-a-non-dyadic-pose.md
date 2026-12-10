---
id: a-cone-sliver-cut-through-its-apex-is-unasked-in-a-non-dyadic-pose
kind: issue
title: The cone slivers cut through their apex past a graze are asked on the dyadic grid only: no pose turns them by an angle with no dyadic sine or shifts them off the grid
status: closed
opened: 2026-12-10
closed: 2026-12-10
priority: P1
cost: E
---

## Finding

Filed by lane `embedcone/apex-planes` (2026-12-10, PR 8840's fix pass).
`a_cone_cut_through_its_apex_past_a_graze_is_embedded_where_its_plane_holds_both_rulings`
and `a_cone_cut_a_thousandth_past_a_graze_holds_turned_and_mirrored_and_runs_its_distance_walk_out_of_depth_elsewhere`
(`crates/sweep/tests/self_intersection_proves_injectivity.rs`) ask two
cones, one off the dyadic grid in its radius and height (`0.7`, `0.9`),
in every `SplitPose`. The apex, the axis and the cut stay on the grid in
each, so no pose reads the slivers turned by an angle with no dyadic
sine or shifted off the grid, the program's non-dyadic pose.

## What is needed

Both pins asked in a non-dyadic pose as well (a turn about a generic
axis by such an angle, and an off-grid shift), at the verdicts the
other poses read or with any difference traced.

## Closed

Closed 2026-12-10 by `embedcone/rate-axis`. `SplitPose::NonDyadic`
(`crates/sweep/tests/self_intersection_proves_injectivity.rs`) moves the
split cone by a third of a radian about the axis `(1, 2, 2)/3` through
`(1/3, 2/9, −1/5)`, then by `(1/3, −1/7, 1/11)`; `SLIVER_POSES` adds it
to the four, and every sliver pin loops it:
`a_cone_cut_through_its_apex_past_a_graze_is_embedded_where_its_plane_holds_both_rulings`
(`Embedded` non-dyadic, as in every pose),
`a_cone_cut_a_thousandth_past_a_graze_holds_turned_and_mirrored_and_runs_its_distance_walk_out_of_depth_elsewhere`
and `a_cone_cut_a_millionth_past_a_graze_refuses_at_its_apex_short_of_the_pair_budget`.
Measured before the rate's axis (run 48562006686), the non-dyadic pose
read as as built and out in each pin except the millionth's `10⁻⁵`,
which refuses there as turned and mirrored do; the pins say so.
