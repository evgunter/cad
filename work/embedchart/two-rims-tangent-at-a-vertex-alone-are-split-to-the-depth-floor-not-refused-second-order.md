---
id: two-rims-tangent-at-a-vertex-alone-are-split-to-the-depth-floor-not-refused-second-order
kind: issue
title: Two walls whose rims are tangent at a vertex the pair shares alone have tangent cones sharing the rims' tangent line, no first-order separator parts them, and the pair is split to the depth floor rather than refused second order
status: open
opened: 2026-12-02
priority: P2
cost: E
---


## Finding

Found by EMBEDCHART's lane `embedchart/unparted-vertex` (2026-12-02),
tracing the "two circles through one vertex" witnesses of
`a-shared-vertex-the-chart-holds-on-one-clip-only-reads-no-zero` with
each presented piece printed (`origin/embedchart/unparted-vertex-measure`,
`TMP_UV`).

In `sweep::all a_cylinder_through_a_hole_tangent_to_its_wall::*` (by
pose 48 refused asks of 416, beside other holes 12 of 112, turned 18
of 150) and
`a_closed_conic_in_the_partners_face::a_boss_over_two_holes_tangent_outside_with_no_vertex_at_either_touch`
(16 of 80), every refusing pair is two cylinder walls whose rims are
tangent at the one vertex they share, one wall leaving the rims'
plane up and the other down (the boss's rim and the hole's at
`(0.3, 0, 0)`; the cylinder's section circle and the hole's rim on the
plate's face). Presented two ways:

- **Each rim through the vertex mid-side**: `Of(None)` both on main;
  since `embedchart/unparted-vertex`, `Zero::Through` both. A side
  through a vertex is read only against a partner whose zero is
  nothing or that vertex (`through_read`), and each separator holding
  one rim lists that rim alone, so neither is read against the other.
- **Each rim's seam vertex at the touch** (`BothThere`): `Of(Point)`
  both, corners whose axes share the rims' tangent `+y`
  (`3v1` `(+y, +z)` against `15v1` `(+y, −z)`); `wedges_apart` finds
  no parting normal worth the name.

The two faces' tangent cones at the vertex are half planes bounded by
the one tangent line, so no plane through the vertex parts them to
first order. They are apart: the rims meet only at the vertex and the
walls leave the plane holding both to opposite sides. A separator
that parts them has to vanish on both rims, which exists exactly only
where the two stored circles are one plane or one sphere as stored
values (as built on the axes; not turned), so no reading of this kind
holds in every pose.

## The question

Should a pair whose two zeros are circle sides (or corners on them)
tangent at a vertex the pair shares alone refuse typed at the root
(`Uncertified { arm: SecondOrder }`, the arm the module names for a
contact no first-order separator parts) rather than split to depth
40 and refuse `Uncertified { Departure }`? Every cell holding the
vertex reads the same, so the split decides nothing; the refusal
changes the reason reported and the cost, and extends what
`SecondOrder` names (today a wedge-0/2π edge, `cusp`).

## Evidence

- The `Crosses` asks on these bodies (24 by pose, 12 beside other
  holes, 6 turned) are honest: each names two walls tangent along the
  ruling through `(0.3, 0)` at stations `v = −0.25` and `0.75`, a
  distance of about `2e-16`, the plate less the cylinder pinching
  there as the test file's docs say. They are not these refusals.
