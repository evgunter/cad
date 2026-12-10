---
id: a-cone-sliver-cut-through-its-apex-is-unasked-in-a-non-dyadic-pose
kind: issue
title: The cone slivers cut through their apex past a graze are asked on the dyadic grid only: no pose turns them by an angle with no dyadic sine or shifts them off the grid
status: open
opened: 2026-12-10
priority: P1
cost: E
---

## Finding

Filed by lane `embedcone/apex-planes` (2026-12-10, PR 8840's fix pass).
`a_cone_cut_through_its_apex_past_a_graze_is_embedded_where_its_plane_holds_both_rulings`
and `a_cone_cut_a_thousandth_past_a_graze_refuses_beside_its_ruling_at_the_walks_depth`
(`crates/sweep/tests/self_intersection_proves_injectivity.rs`) ask two
cones, one off the dyadic grid in its radius and height (`0.7`, `0.9`),
in every `SplitPose`. The apex, the axis and the cut stay on the grid in
each, so no pose reads the slivers turned by an angle with no dyadic
sine or shifted off the grid, the program's non-dyadic pose.

## What is needed

Both pins asked in a non-dyadic pose as well (a turn about a generic
axis by such an angle, and an off-grid shift), at the verdicts the
other poses read or with any difference traced.
