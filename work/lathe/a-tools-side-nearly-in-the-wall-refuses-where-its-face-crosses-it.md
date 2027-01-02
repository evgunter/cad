---
id: a-tools-side-nearly-in-the-wall-refuses-where-its-face-crosses-it
kind: issue
title: A pierce refuses where the one direction read inside a tool's face lies nearly in the wall's tangent plane
status: open
opened: 2026-12-25
priority: P2
cost: M
refs: [a-plane-nearly-along-a-leaned-wall-refuses-where-a-round-one-builds, a-boolean-cuts-no-elliptic-cylinder-wall]
---

Found by the review of PR 10976 (its slender poses) and by its leaned lens at
ε 1e-6, 2026-12-25.

Where a tool's edge pierces a wall, each of the edge's two faces is a half turn
about the pierce, split at the direction inside the face that is square to the
edge (`build_sectors`, `crates/topo/src/boolean/sectors.rs`). That direction is
read against the wall as an edge's is, by its slope `s` off the tangent plane,
and charged for the wall's bend (`crates/topo/src/bound_side.rs`, `read`): it
has to stand `s²L/4` off, `L` the lever, past the band. A direction that
happens to lie nearly in the tangent plane does not, and the operation refuses
(`CurvedSectorSideUnsupported`, or `PierceCurvature` in the band and wherever
`L` is a bound, as an elliptic wall's is), though the edge itself crosses the
wall steeply and the face with it.

The direction is no line of the tool: any other direction inside the face
between the edge's two halves splits it as well. The charge is the same on a
round wall. A leaned wall meets it at other poses than its upright twin, since
the shear turns the direction, and a slender one oftener, since `L` is short
at its sharp end.

- At 1e-6 the lens of `a_leaned_lens_combines_as_its_twin`
  (`crates/sweep/tests/a_box_and_a_leaned_wall_combine_as_their_twins.rs`)
  refuses three of the tools, 12 results of 88: one side is `8.1e-4` off the
  tangent plane at `L = 1`, which stands 1.6e-7 off.
- At 1e-9, 20 : 1, a level box flush with a cap of a ring leaned 81.4°:
  8.6e-9 (`POSE=101000001 review_10976 slender 1 60` on `lathe/review-10976`).
- `a_side_nearly_in_the_wall_is_undecided_within_its_bend`, in the same file,
  poses a block so at any ε.

## Since 2027-01-02 an elliptic wall's bend is read along the direction

On an elliptic wall `L` is the lever of the wall's section over `sin²` of the direction's angle to the
wall's axis now (`ChargeLever::along`, `crates/topo/src/bound_side.rs`), since a wall
is straight along its axis. Two poses build for it at 1e-6: a ring across a leaned
post, whose face splits at a direction 0.0054 off the wall and 0.38 rad off its
rulings, and the obround of
`a-plane-nearly-along-a-leaned-wall-refuses-where-a-round-one-builds`. It makes the
window narrower by `sin` and does not close it. The lens's three tools still refuse,
and what this row asks for is the same.

## Done when

A face whose own two sides are decided along the edge is split at a direction
that the wall's bend leaves decided, wherever there is one; the three poses
above build as their twins; and a face that does lie in the tangent plane is
read as it is now.
