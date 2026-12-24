---
id: point-in-solid-refuses-a-ruled-face-a-spline-bounds
kind: issue
title: point_in_solid refuses PartialConeFace and WallOutlineUnsupported near a cone or cylinder face a marched section's spline edge bounds: ruled_face_region reads lines and conics only
status: closed
opened: 2026-11-24
closed: 2026-12-23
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

## Closed (2026-12-23): the cone's roster takes splines

Branch `inside/ruled-face-spline-bounds`.

- **What was left.** The cylinder already read a spline edge on main.
  The cone's roster stopped at lines, circles and ellipses, because its
  reading placed an edge on a nappe by one point, and a spline may run
  through the apex onto both. `RuledFaceRegion::rises_onto` now reads a
  spline over its whole run: off the query's nappe only where every
  piece's control net rises no farther onto it than the band's zero
  (`bool_ruled_region_spline_nappe`). Every other reading of a spline
  edge (the boundary first, the crossings of each leg) was already
  common to both surfaces.
- **The rod across the frustum**
  (`reach_cone_root_lane::every_op_of_a_rod_across_a_cone_wall_answers_its_truth`):
  every grid point of all four ops answers as the operands' closed forms
  do, at ε 1e-6, 1e-9 and 1e-12.
- **The ball beside the apex**
  (`a_ball_cut_from_a_cone_beside_its_apex`): at ε 1e-9 the cone less
  the ball builds at `d` of 3·10⁻³, 10⁻³ and 10⁻⁴, and at 1e-12 at
  10⁻⁵ too, each to its closed-form volume. At ε 1e-9 and `d = 10⁻⁵` it
  still refuses, `RayExhausted`: the severed tip lies where no ray from
  it reads, on the uncut cone as well
  (`a-cones-tip-severed-inside-the-rays-apex-shell-refuses-its-sort`).
- **The narrow cone less `K`**
  (`a_rod_crossing_a_cones_side_at_a_tangency`) builds, and that file's
  points inside `K`, which the door refused, all answer.
- **A crossing read in band no longer sets aside a path it cannot
  change.** A spline through a cone's apex meets every ruling's plane
  there, with a reach too wide to say which nappe, and that set aside
  every ruling. `OnSurface::meet` now hands such a meeting on with what
  its section reading said (`MeetSide`). `region::meetings` drops it
  where it is off the leg for every point within its reach, and
  otherwise offers it to the path unread: decided farther than the
  closest crossing it changes nothing. Where it is the closest, or not
  told apart from it, its fault is the path's. A window read in band is read over all of it the same
  way. Without this, balls through the moved cone's apex refused
  `CycleSideUndecided` once the cone read splines.
- **Klein wall 4** (measured 2026-12-23): at ε 1e-6 and 1e-9 it no longer stops at this probe. It
  sorts its pieces and stops later, at `CurvedPairUnsupported` for a
  cylinder against a spline in the interior-loop guard
  (`work/splice/the-interior-loop-guard-has-no-spline-by-curved-analytic-arm.md`).
  At 1e-12 it stops where it did, at a volume over the trimmed lane's
  span limit, now for two solids: the loop is a hollow tube, so the cut
  leaves a disc of the bulb's wall loose in its bore. Both shells were
  there before; the disc's role was unread, so `sort_into_pieces` left it
  under the bulb's solid.
