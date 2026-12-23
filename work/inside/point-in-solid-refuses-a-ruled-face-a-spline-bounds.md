---
id: point-in-solid-refuses-a-ruled-face-a-spline-bounds
kind: issue
title: point_in_solid refuses PartialConeFace and WallOutlineUnsupported near a cone or cylinder face a marched section's spline edge bounds: ruled_face_region reads lines and conics only
status: closed
opened: 2026-11-24
closed: 2026-12-23
priority: P2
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

## Resolution (EMBEDGATE, 2026-12-23)

`ruled_face_region` reads a spline edge on a cone too, where the edge is
decided to lie whole on one nappe (`one_nappe`); a cylinder's it read
already. The two harnesses that let the door refuse a point now ask every
point answered:

- `reach_cone_root_lane::every_op_on_a_cone_wall_answers_its_truth_or_refuses_typed`:
  340 or 341 points in each of the four ops, all answered, all right;
- `a_rod_crossing_a_cones_side_at_a_tangency`'s narrow cone with `K`
  second: 291 of 291 in each op, none wrong, and its difference, which
  refused at the shell probe, builds at its volume.

The apex pose above builds its difference at `d` of 3·10⁻³, 10⁻³ and
10⁻⁴. At 10⁻⁵ it refuses `RayExhausted` instead, which is
`a-cone-less-a-ball-1e-5-from-its-apex-exhausts-the-shell-probes-rays`.

A cone face whose spline edge ends at the apex, crosses it, or comes
within the band of its level still has no region and refuses
`PartialConeFace`.
