---
id: main-red-large-turned-balls-split-nowhere-at-the-least-eps
kind: issue
title: main red: at the least ε no large turned ball splits a pair, and the row asks that one does
status: closed
opened: 2026-12-27
closed: 2026-12-28
pr: 12026
priority: P1
cost: E
---

`sweep::all self_intersection_proves_injectivity::large_turned_balls_are_read_at_their_own_radius` fails at ε 1.37e-12
(`crates/sweep/tests/self_intersection_proves_injectivity.rs:796`): "0 splits", where the row asks that one of its
three balls splits a pair at the least ε. All three hold, and the row passes at the default ε.

Met by hosted run 52175075542 (at 15d58786e0d) and met again locally with that branch's one source change,
`crates/geom-brep/src/shared_run.rs`, put back to main's: so it is main's. What moved it has not been looked for. The
row says itself that a ball splits by its rows' rounding, so three balls that no longer round apart red it with nothing
wrong in the reading.

**Closes when** the row finds a split at the least ε again, or asks for the radius in a way that rounding does not move.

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
