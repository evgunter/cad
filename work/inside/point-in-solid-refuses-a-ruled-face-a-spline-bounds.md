---
id: point-in-solid-refuses-a-ruled-face-a-spline-bounds
kind: issue
title: point_in_solid refuses PartialConeFace and WallOutlineUnsupported near a cone or cylinder face a marched section's spline edge bounds: ruled_face_region reads lines and conics only
status: open
opened: 2026-11-24
priority: P0
cost: M
refs: [the-join-reads-the-cone-pairs-on-the-value]
---


Filed by SECTCONE's join cone-pair unit (`work/sectcone/the-join-reads-the-cone-pairs-on-the-value.md`, PR 7735).

## Measured

`crates/sweep/tests/reach_cone_root_lane.rs`
`every_op_on_a_cone_wall_answers_its_truth_or_refuses_typed`, the tilted
rod across the narrowing frustum. Every op builds; `∪` and `∩` hold their
closed-form volumes and pass tier 3. The cone face that the marched cone × cylinder
section bounds then refuses `point_in_solid`: for example, `∪` at
`(−0.9214, 0.6714, 0)` refuses `PointInSolidError::PartialConeFace`, and
the rod's wall refuses `∩` at `(−0.8071, 0.3286, 0.0429)` with
`WallOutlineUnsupported`.
The row reads membership at every grid point the door answers, and counts
the refusals (`membership_off_the_cone_face`).

## Where

`topo` `solid_contain.rs`, the `FaceGeo::PartialCone` and
`FaceGeo::PartialWall` arms. The cone arm refuses a
point on the cone within reach of the face, and a ray that meets the cone
ahead within reach, wherever `ruled_region::ruled_face_region` answers
`None`. It answers `None` for a boundary edge that is not a line, a circle
or an ellipse. The wall arm refuses a ray's hit the face could contain on
the same `None`. Every cone pair the section value marches (cone × cylinder,
cone × cone, cone × sphere) leaves its cone face, and a cylinder partner's wall, bounded by such a
spline edge.

## What a fix supplies

A cone or cylinder face's region bounded by a fitted edge, read through the edge's
pcurve on the cone's chart, for example.


## A pose where it stops the boolean (2026-12-05)

Found by PR 8331's review (TESSLANE, `tesslane/near-pole-circle`). `mesh`'s `chords::tests::near_a_cones_apex_the_count_does_not_grow_as_the_distance_shrinks` fixture: a cone of base radius 1.2 and half angle 30° about `y`, and a ball of radius 0.05 whose section circle passes about `d` from the apex (centre `0.05 + d` down a meridian turned 0.7 off the seam). At ε 10⁻⁹ the cone less the ball refuses `Pieces(Probe { shell, source: PartialConeFace { face } })` at `d` of 3·10⁻³, 10⁻³, 10⁻⁴ and 10⁻⁵, and builds at 10⁻². The ball less the cone, their intersection and their union build at every one of those `d`. The review read the same refusal on the base it compared against (PR 8033's head, `06c254b763`).

## Klein wall 4 stops here (2026-12-22)

Since the spline × cone section (PR 9817) the tour's bulb less its loop
(`demos/tour/src/klein.rs`, `wall4_pinned`) passes the join and the
descriptions and refuses `Pieces(Probe { shell: 5v1, source:
PartialConeFace { face: 22v3 } })` at
ε 1e-6 and 1e-9. At 1e-12 the pieces sort and it stops later, at its
volume. The loop's spline walls cut
the bulb's cone, so its face is bounded by marched section edges. That
those are what `ruled_face_region` declines on this face is inferred from
the arm above, not traced. P0 because the curved demo joins wait on this
row (`work/splice/curved-demo-joins-build.md`).
