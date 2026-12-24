---
id: two-rims-tangent-at-a-vertex-alone-are-split-to-the-depth-floor-not-refused-second-order
kind: issue
title: Two walls whose rims are tangent at a vertex the pair shares alone have tangent cones sharing the rims' tangent line, no first-order separator parts them, and the pair is split to the depth floor rather than refused second order
status: closed
opened: 2026-12-02
closed: 2026-12-24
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

## A second witness: rims crossing on tangent walls (EMBEDCHART, 2026-12-07)

From `embedchart/plane-four-walls`, on `origin/embedchart/plane-four-walls-measure`
(the census door from `embedchart/sharp-notch-two-piece-measure` on main
`55ffcb561e`, plus `TMP_PFW2` printing each departure by depth and
`TMP_READON` reading on past a refusal), dev profile at opt-level 1, `f64`.

`sweep::all sheets_part_on_slanted_rims::rims_crossing_on_tangent_walls_build_every_op`
refuses 18 of its 180 at-rest asks, two ops per tilt. The gate reports 6 as
`Uncertified { Departure }` at the crossing vertex `V` (`(2, 0, 0)`) and 12 as
`Budget { Depth { 40 } }`. Read on past the first refusal, every refusal in
every refused ask is `departure`'s split reaching depth 40 at `V`, the pair
sharing `V` alone and both faces presented, a corner `Zero::Point` against a
`Zero::Curve`, with no separator offered. The pairs are the two tangent walls
(the inner rod's and the outer's, internally tangent along the ruling through
`V`) and a cap against the other rod's wall, its rim internally tangent to
that wall at `V`. Both are tangent at `V` to second order: every plane
through `V` puts the two faces on one side of it, near `V`.

The 12 `Budget` refusals name the same face pairs as the departure floors
(e.g. `2v3`/`4v1`). They are the distance walk splitting the same cell pair at
`V` to its floor. That is the shape of EMBEDWALK's
`a-grazing-planes-bodies-run-the-distance-walk-to-the-depth-floor`, which
this lane did not trace further.

This witness was carried by
`a-planes-four-walls-at-one-vertex-are-read-by-no-presentation` until this
measure. The plane's four walls at `V` are unread in every refused ask, to
depth 11 or so, but never refuse: the carrier arm certifies each of their
pairs by the plane's carrier once the partner is presented.

## Re-measured 2026-12-17 on `bf4bee2c0d` (`embedchart/p2-triage`)

CHANGED. Through the census door of `embedchart/run-junction-measure-final` `a9195069a8` (clearance.rs and validate.rs only), dev opt-level 1, on `embedchart/p2-triage-measure`, `f64`. The first witness no longer refuses.
The second refuses half as often, and it also reads `Crosses`:

| test | before (refused / asked) | now |
|---|---|---|
| `a_cylinder_through_a_hole_tangent_to_its_wall::…_by_pose` | 48 / 416 | 392 E / 24 C / 0 R |
| `a_cylinder_through_a_hole_tangent_to_its_wall::…_beside_other_holes` | 12 / 112 | 100 E / 12 C / 0 R |
| `a_cylinder_through_a_hole_tangent_to_its_wall::…_turned` | 18 / 150 | 144 E / 6 C / 0 R |
| `a_closed_conic_in_the_partners_face::a_boss_over_two_holes_tangent_outside_with_no_vertex_at_either_touch` | 16 / 80 | 80 E / 0 R |
| `sheets_part_on_slanted_rims::rims_crossing_on_tangent_walls_build_every_op` | 18 / 180 (6 `Departure` at `V`, 12 `Budget`) | 162 E / 9 C / 9 R (8 `Budget(Depth 40)`, 1 `Departure` at `10v1`) |

The `Crosses` on the cylinder tests are the 24, 12 and 6 that the row
calls honest. The 9 `Crosses` on the slanted rims are
`Coincidence` at 1.8e-15 to 5.7e-10, on `2v3` × `4v1`, `4v1` × `9v1`,
`3v1` × `8v15` and `4v1` × `6v7`. The row's account of that test does not
mention them, and they were not traced. What moved the counts was not
bisected.

## After `embedchart/vertex-alone` (2026-12-17, PR 9557)

Measured through the census door of `a9195069a8`, dev opt-level 1,
`f64`. A pair of faces that share a vertex alone is now the
certificate's beside the vertex. The slanted rims' `A ∪ B` refuses
`Uncertified { Vertex(10v1), Departure }` at all 9 tilts, where 8 were
`Budget(Depth 40)`. Their `B − A`, which read `Crosses(Coincidence)` by
distance, refuses `Uncertified { Vertex, Departure }` at all 9 tilts.
The `Departure` floor at the vertex is this row's question, still open.

## Closed (2026-12-24, tracker clean-up): merged into `two-faces-that-share-a-vertex-alone-and-touch-anywhere-in-the-band-spend-the-pair-budget`

`two-faces-that-share-a-vertex-alone-and-touch-anywhere-in-the-band-spend-the-pair-budget` now carries this finding, its evidence and what its fix needs.
