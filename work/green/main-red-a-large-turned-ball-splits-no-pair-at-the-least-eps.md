---
id: main-red-a-large-turned-ball-splits-no-pair-at-the-least-eps
kind: issue
title: main red: large_turned_balls_are_read_at_their_own_radius finds no ball that splits a pair at 1.37e-12
status: closed
opened: 2026-12-27
closed: 2026-12-28
pr: 12026
priority: P1
cost: E
---


`self_intersection_proves_injectivity::large_turned_balls_are_read_at_their_own_radius`
(`crates/sweep/tests/self_intersection_proves_injectivity.rs`) fails at ε
1.37e-12 and passes at 1e-9 and 1e-6:

    assertion `left == right` failed: 0 splits
      left: false
     right: true

Seen in the hosted kernel jobs of two branches that share nothing but main: PR
11816 at c23eb85ea6 (main fa41d1ce43 merged in; it touches spline walls alone)
and `boxfinish/a-turn-keeps-what-its-axis-holds` at d5051d8bc6 (run
52173336054). It passed on main 9a2ec50549. Not run on main itself, and not
traced to a merge.

All three balls hold, so no answer is wrong. The row asks that rounding set the
two rows of a meridian far enough apart, on one of three balls, for a pair to
split. Its doc says that this is the rows' rounding, and something on main
since has made it smaller, on these three at least.

## Done when

The row has a ball that splits at the least ε, or shows by other means that the
reading is given the ball's own radius; and it turns red when the reading is
given the radius 1.

## Closed (PR 12026)

The gap is stated and no longer left to rounding.
`topo`'s `clearance::one_chart_rows::a_meridians_rows_are_conceded_at_the_spheres_own_radius`
holds the two rows of the shared meridian 12 and 30 floats apart, on the
sphere where 20 floats are the tolerance: 0.6 of it is read and 1.5 of it is
not, and both are read on the unit sphere. It is red with the reading given
the radius 1, with a cluster conceded by its angle alone, and with no width
conceded, at 1e-6, 1e-9 and 1.37e-12. It stands in `topo` because a finished
body's rows are its own rounding, which no caller states.

The three balls stay, as `large_turned_balls_hold`, without their splits.

**Which merge took the splits away is not found.** Read by diff alone, none of
the merges between `9a2ec50549` and `fa41d1ce43` changes a number that a
revolved, turned or cut ball is built from.
