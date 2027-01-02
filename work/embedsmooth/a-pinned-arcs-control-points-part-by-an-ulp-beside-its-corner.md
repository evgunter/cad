---
id: a-pinned-arcs-control-points-part-by-an-ulp-beside-its-corner
kind: issue
title: A lofted wall whose ruling vanishes to second order, or whose net is flat, is built an ulp off it, so its curvature at the corner is unbounded
status: closed
opened: 2026-12-24
priority: P1
cost: M
closed: 2027-01-02
pr: 11667
---

**What happens.** A pinned corner's walls hold the corner itself exactly:
`pin_strips` (`crates/sweep/src/skin.rs`) writes one section's end control
point into the next's. It does nothing for the control point beside it,
nor for a face the pose keeps flat, and there the sections' own rounding
stands:

- a half disc turned about the tangent at its crown keeps that tangent, so
  its arcs share the control point beside the corner too, and the wall's
  ruling vanishes twice over there. As built the two read
  `(1, 0.9999999999999998, 0)` and `(1, 0.9999999999999998, 5.6e-17)`
  (`a_pinned_sub_arc_joint_builds_as_a_pinned_corner`,
  `crates/sweep/tests/pinned_corners_build.rs`;
  `a_joint_pinned_in_one_slab_only_refuses_at_degree_two_and_builds_at_one`
  and the second corner of `a_full_turns_pinned_vertex_builds`,
  `crates/sweep/tests/pinned_corners_at_the_loft_door.rs`);
- the wedge a profile turns through about one of its edges has a flat fan
  for a wall, whose middle control point is built at `z =
  -0.30000000000000004` against `-0.3`
  (`a_sweep_turning_about_a_profile_edge_builds_its_wedge`, the same
  file). The net is not flat, so the fan is read as an apex.

**Why it matters.** The surface as built bends without useful bound within
about an ulp of the corner: over that stretch the ruling's direction is
the rounding's. So the crossing arm reads nothing, or `2e-32` m, and that
is the truth about the stored chart. No tighter bound helps: the
quotient with the vanishing factor divided out
(`geom_core::spline::cell_second_quotients_and_ruled`) reads these corners where
the control points are equal, as the first corner of the full turn is and
reads. With an unread edge refused at rest these rims refuse.

**The two ways out.** Build the control points equal where the poses
state they are (the tangent the motion holds, the plane it keeps), as
`pin_strips` does for the corner; or let the reader hold a chart to
within ε of one it reads. The first changes no reader and leaves the
stored chart exact.

**Done when** the four rows above build with an unread edge refused at
rest, so far as this is what stops them.

## Read 2026-12-26 (nothing run)

Does `pin_strips` still leave the neighbour alone? Yes. In `crates/sweep/src/skin.rs` it writes control
point 0 of strip `j`, the last of the strip before, and each sub-arc joint's own column, and no other. What
it is given says no more than that: its `pinned(l, j, s)` and `joint(l, j, i, s)` are verdicts that one
point is held between two sections. Nothing tells it that the motion holds a tangent or keeps a plane. So
the first way out needs a new verdict from the loft door beside those two (`body_walls` passes both in),
and not only a wider write in `pin_strips`.

## Closed

The first way out, for the tangent. The stacking door decides whether each
control point beside a pinned corner or joint is held too (`held_beside`,
`crates/sweep/src/loft/stacking.rs`), and the skin writes a held one as one
point (`pin_strips`). Three of the four rows build with an unread edge refused
at rest, and each asserts that its net holds the points as one:
`a_pinned_sub_arc_joint_builds_as_a_pinned_corner`,
`a_joint_pinned_in_one_slab_only_refuses_at_degree_two_and_builds_at_one` and
`a_full_turns_pinned_vertex_builds`.

The fourth, the flat fan, has another cause: its points turn with the motion
and only their plane is kept, which no net of `f64` points holds in a pose
square to no axis. It is
`a-wall-a-motion-keeps-in-one-plane-is-built-off-it-by-rounding`, and the
contact reader's arm at an apex cures it.
