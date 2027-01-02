---
id: an-edge-that-touches-a-spline-face-or-a-spline-edge-that-touches-a-plane-refuses
kind: issue
title: A spline edge that touches a plane, and a line that touches a spline face, refuse, where a circle touching a plane is recorded
status: dispatched
opened: 2026-12-24
priority: P1
cost: M
refs: [an-uncovered-edge-tangent-to-a-fillet-at-the-curved-operands-vertex-refuses]
---

Found while weighing what a cut may state of its own crossings, on
`ux/crossing-read-back`.

## What was measured

Each edge dips half the band's zero past the face, strictly inside both,
and the reduction sweep reads the pair at ε 1e-9, 1e-6 and 1e-12:

| edge | face | what the sweep does |
|---|---|---|
| circle | plane | records one touch, with its margin |
| spline | plane | refuses `Escalated`, `CompositeRead::PastTheBand` at 1e-9 |
| line | spline face | refuses `SplineCrossingUnsettled`, `Floor` |
| line | cylinder | refuses `CurvedPierceUnsupported` |

The rows are `a_dip_within_the_band_is_never_two_crossings` and
`a_dip_within_the_band_of_a_spline_face_is_never_two_crossings`
(`crates/topo/src/boolean/crossed_end_rows.rs`). They read the sweep and
not a whole Boolean, and they pin each refusal by its variant, so the
unit that builds a touch turns them.

The line on a cylinder is
`work/reachhold/an-uncovered-edge-tangent-to-a-fillet-at-the-curved-operands-vertex-refuses.md`,
whose question is what may cover such a touch. This row is the two
spline arms.

## Why

DESIGN `[coincidence]` reads a Zero as one coincidence, and
`[coincidence.booleans]` glues it where an arm exists for the pair. A
circle on a plane has one: the pose answers its double root
(`MeetingKind::Touch`). The spline arms answer crossings only:

- **A spline edge on an analytic face** (`curve_face::composite`): a
  crossing is a monotone piece whose two ends read past the band on
  opposite sides, and the module's docs say a touch refuses.
- **An edge on a spline face** (`curve_face::spline_face` and
  `line_patch`): the walk isolates a meeting only where its Jacobian is
  invertible, and at a touch it is not, so the box or cell there goes to
  the floor.

So the refusal is typed, and nothing is answered wrongly. An operation
whose pair reaches either arm refuses with it, where a cut whose plane
touches a rounded edge builds.

The second arm also refuses well past the band: at ε 1e-9 the line
through the dome refuses `Floor` 11 and 20 zero bands deep, where two
crossings are definite, and answers at 100. At 1e-12 it refuses at 100.

## What done looks like

- A touch inside the span is answered as one meeting, with the margin
  that decided it Zero, on the spline × plane arm first.
- A dip in the band's gap still refuses, and one past it is still two
  crossings.
- Or a decision that the touch stays a refusal, stated beside the rule in
  `crates/topo/README.md` ("An edge that only touches the other
  operand's surface is not an event").

## On whole bodies

P1 since 2026-12-24 (it was P3), because a round part set against a flat
one is ordinary. Measured on main 1a12c31d22 at ε 1e-9: a barrel lofted
through sections of radius 1, 1.4 and 1 at degree 2, and a block that
touches its belly from outside at x = 1.4. Union, intersection and
subtraction all refuse, `Escalated` on `CompositeRead::PastTheBand`. The
same loft with a waist, and a block whose side touches the waist, refuses
the same way.

- 2026-12-24 — dispatched: SECTARMS builds it as "the belly touch" (its log, 14:10Z and 17:03Z), after PR 10531. (SPLICE orchestrator)

- 2026-12-26 — on main at f6317dfb8d a barrel that touches a flat face at one
  point **inside one of its walls** builds
  (`crates/sweep/tests/a_barrel_standing_on_a_slanted_plane.rs`). The pose of
  *On whole bodies* touches at a seam between two walls, which is an edge's own
  touch. On main at 0a429e6f53 (2026-12-28) all three of its operations still
  refuse at 1e-6, 1e-9 and 1.37e-12, `Escalated` on
  `CompositeRead::PastTheBand`. What is left is the two spline arms of the
  table. `a_dip_within_the_band_is_never_two_crossings` and
  `a_dip_within_the_band_of_a_spline_face_is_never_two_crossings` hold both
  refusals, and `a_face_that_ends_inside_the_near_arc_is_not_glued` and
  `an_edge_lying_in_a_wall_still_there_refuses` hold the second on whole bodies.

- 2026-12-29 — the spline edge on a plane is built: a touch inside the span is
  one meeting where its turn stands within the band's zero, refuses in the gap,
  and past it is none or two crossings (`curve_face::composite`). On whole
  bodies the square barrel set corner-on builds against a brick, from outside
  and inside a hole of its shape, in every operation and both orders, and its
  census is clear (`crates/sweep/tests/a_corner_edge_touching_a_plane.rs`).
  The waist's touch is its own row
  ([the pinched section](a-lofts-corner-edge-touching-a-plane-at-its-waist-refuses-its-pinched-section.md)).
  What is left here is the line on a spline face.
