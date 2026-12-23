---
id: fourteen-bodies-refused-where-two-faces-meet-at-one-vertex
kind: issue
title: Fourteen valid bodies the at-rest gate refuses where two faces meet at one vertex: several causes, not one missing reading
status: open
opened: 2026-12-23
priority: P1
---

## Finding

The landing census's V-TANGENT group (`probes/landing-census/reds.tsv` on
`embedgate/landing-census`) holds 14 tests. Measured on the merged head
`85793e605a`, `f64`, default ε, opt-level 1.

- **Thirteen still refuse**, and one passes:
  `corner_patch_chart_poles::every_corner_patch…`, whose census red is the
  old gate's.
- **The refusals have fourteen causes**, listed below. Several tests hold
  more than one. No one reading covers most of the tests.
- **I read every body as valid.** With the gate's refusal logged and passed,
  twelve of the thirteen tests hold: closed-form volumes, tiers 1 to 3 and
  tier 3′ where the test asks them. The thirteenth, `no_body_at_the_crossing_rims…`,
  was cut off at 25 minutes; it builds the same bodies as
  `rims_crossing…`, which holds. "Why each body is valid" gives the exact
  argument per contact.
- **None of it is close to ε.** Every tangent contact but one parts by at least
  4·10⁷ ε at its own reach. The exception is the fillet of radius `3·Kε`,
  which parts by 30 ε.

## The contacts

A pair is one refused pair of faces, over every body the test builds.
"Edge" is the edge's own curvature off the other face's surface, in 1/m.
"Corner" is the angle of each face at the vertex.

| test | pairs | faces | corners | edge | causes |
|---|---|---|---|---|---|
| `a_plane_tangent_to_a_two_arc_holes_rim_splits_sound` | 4 | plane, cylinder at 90° | 180, 90 | 0.40 | 1 |
| `a_boolean_tangent_to_a_two_arc_holes_rim_builds_sound` | 6 | plane, cylinder at 67° to 90° | 180, 90 | 0.42 to 1.0 | 1, 2 |
| same | 1 | plane, plane at 23° | 180, 180 | 0.42 | 2 |
| same | 1 | two faces of one plane | 180, 180 | 0 off it | 2, 3 |
| `a_tilted_dipping_round_meets_the_slab_in_its_closed_form` | 4 | plane, cylinder at 90° | 180, 90 | 1.46, 3.23 | 1 |
| same | 2 | plane, cylinder sharing an edge | horns | 0.09, 0.96 | 14 |
| `ellipse_rims_tangent_outside_build_every_op` | 32 | two cylinders, one tangent plane | 73 to 180, no overlap | 12.2 | 4 |
| same | 16 | same | same | 12.2 | 7 |
| `two_slanted_rims_tangent_on_the_ruling_build_at_their_touch` | 1 | two cylinders, one tangent plane | 180, 180 | 0.46 | 6 |
| same | 1 | cylinder, plane sharing the rim | 180, horns | none owed | 5 |
| `the_bodies_at_the_slanted_rims_touch_read_right_point_by_point` | 1 + 1 | as the row above | as above | 0.46 | 6, 5 |
| `rims_crossing_on_tangent_walls_build_every_op` | 9 | two cylinders, one tangent plane | overlap 3 to 57 | 0.15 to 0.50 | 9 |
| same | 9 | same | 123 to 180, no overlap | 0.15 to 0.50 | 10 |
| same | 11 | a rod's cap, the other rod's wall | 90, 180 | 0.39 to 0.50 | 7, 8 |
| `no_body_at_the_crossing_rims_is_told_it_crosses` | 25 | the same bodies; one run was cut short | as above | as above | 7 to 10 |
| `a_difference_leaving_a_cusp_beside_a_tangent_box_builds` | 4 | plane, cylinder at 90° | 30, 180 | 1.0 | 8 |
| `review_4781_kiss_with_overlap` | 4 | two planes at 90° | 180, 90 | 1.0 | 7, 8 |
| `the_tangent_site_keeps_building_pure_contacts` | 6 | two cylinders at 17° | 180, 180 | not tangent | 11 |
| `a_half_rods_rim_across_a_rods_wall_moves_with_its_flat_face` | 2 | two faces of one cylinder | 270, 90 | same surface | 12 |
| `the_contact_recourse_is_followable_at_each_site_kind` | 24 | plane, sphere of radius 3·10⁻⁸ | 90, 90, opposite | 3.3·10⁷ | 13 |

## The causes

**Measured** means a switch turned the pair from refused to certified.
**Traced** means the reading's own numbers show the stop, and no fix ran.

1. **An edge leaving outside the other face's corner is asked for a tie**
   (order-two branch). A plane's edge runs straight through the vertex. One
   half is tied to the wall's rim. The other half leaves along the wall's
   *surface* but outside the wall's *face*, so no tie exists and the reading
   refuses. DESIGN calls that the proof's tangency, which owes no fact.
   Measured: with an untied edge owing nothing, the split test's 4 pairs,
   the round's 4 and 7 of the boolean's 8 certify. The order-two lane has filed the same gap as
   `a-tangency-outside-the-other-faces-corner-is-asked-for-a-tie`.
2. **Tier 3 keeps no tie across a shared point key.** In `A ∪ B` the touch
   is two vertices on one point key. Tier 3 ties edges of one vertex only,
   so the facts hold nothing for the six pairs there. Traced. See
   `a-solid-whose-only-ties-are-shared-point-keys-gets-no-sides-reading-at-the-gate`,
   which is about sides at the same ties.
3. **Two faces of one plane that touch at a point.** One is bounded by a
   line and the other by an arc tangent to it. Neither surface separates
   them; a plane square to the face through the line would. Traced.
4. **The stuck check refuses before the tied-vertex proof is asked.**
   `injective::stuck` holds that a curve read on past the vertex is read
   against no partner that is itself read past it. `tied_apart` reads
   exactly that pair, and answers yes on these. Measured: with `tied_apart`
   asked first, all 32 pairs certify.
5. **A face stuck at a corner of two shared arcs is refused at the root.**
   Measured: split rather than refused, both pairs certify at first order.
   Row: `embedchart/a-face-whose-both-shared-run-the-carrier-signs-is-still-typed-stuck-by-unsigned-against`,
   which says no measured body refuses this way. These two do.
6. **The tied-vertex proof does not read a rim run on through two arcs.**
   One wall's rim is read as one curve along both its arcs (`RunOn`), and
   `tied_side` answers nothing for it. Traced.
7. **A corner with a curved edge is read through a straight-sided
   stand-in.** The stand-in's side is not the edge. On a cylinder it is
   straight in the chart, so it is not on the plane the tied-vertex proof
   reads. On a plane face it leans 1/16 past the edge's tangent (`LEANS`),
   so it crosses the other surface at a sine of 0.062, where the edge itself
   only touches it and bends away. Traced.
8. **Tier 3 keeps no fact for an edge leaving inside the other face's
   corner.** In flight on `embedgate/edge-in-a-corner`. Measured: with the
   fact assumed, the order-two branch certifies the cusp's 4 pairs. The kiss
   and the caps need cause 7 as well.
9. **Two faces overlapping in one tangent plane.** DESIGN lists this body's
   tangency ("two faces at a vertex"), tier 3 keeps no fact of it, and no
   arm reads it: both of the corner's axes are tangent to the other surface.
   Both bend to one side. The mixed term is what is not read. Traced.
10. **Two walls in one tangent plane, each holding half of the ruling they
    touch along.** Neither surface separates the pair, since the other face
    runs along it on the ruling. No plane does either, since both rims bend
    the same way. One surface leaned about the common ray would: `ψ = S + λP`,
    with `S` one wall's surface and `P` the plane of its rim. Derived, not
    built.
11. **Two rims that cross in one plane, the walls leaving it on opposite
    sides.** The only plane that parts the faces holds both rims, so it is
    zero along them and not at the vertex alone. The rims cross at 17°, so
    they meet only there. Traced.
12. **Two faces of one cylinder at a corner of 270° and 90°.** There is no
    second surface to separate from. The two are disjoint in the chart.
    Only a sphere has a one-chart arm. Traced.
13. **The split floor.** A cell stops splitting at `2⁻⁴⁰` of its face's
    area, and here the plane is 1 m across and the sphere 3·10⁻⁸ m.
    Measured: all 24 pairs certify with the floor at `2⁻⁹⁰` and the pair
    budget unchanged.
14. **A curved face's horn beside a shared edge.** Row:
    `embedcorner/a-horn-on-a-curved-faces-chart-is-read-by-no-corner`, which
    had no body until now. Traced: the walk ran 5,662 splits and 95 to
    143 s.

## What the order-two branch certifies

Measured by merging `embedgate/pinned-two-face-pair` at `3726d170e0` onto
`85793e605a`. The branch has moved since, to `489c12dc60`; its rule for
cause 1 reads the same there.

- **As it stands: none of the tests.** The kiss is refused sooner, naming
  the unread tangency, as its design says.
- **With cause 1 fixed:** the two-arc split test in full, and 4 of the
  round's 6 pairs and 7 of the boolean's 8, those last needing cause 2.
- **With tier 3's fact from cause 8 as well:** the cusp test.

## What each test needs

| needs | tests |
|---|---|
| order-two branch, 1 | two-arc split |
| order-two branch, 1, 2, 3 | two-arc boolean |
| order-two branch, 1, 14 | tilted round |
| order-two branch, 8 | cusp beside a box |
| order-two branch, 7, 8 | kiss |
| order-two branch, 7, 8, 9, 10 | rims crossing; no body is told it crosses |
| 4, 7 | ellipse rims |
| 5, 6 | the two slanted-rims touch tests |
| 11 | tangent site |
| 12 | half rod |
| 13 | contact recourse |

`no_body_at_the_crossing_rims_is_told_it_crosses` asserts that `A ∪ B` and
`B − A` are refused at the vertex. It has to be re-pinned when they certify.

## PR 9885 keeps the facts of cause 8

Measured at `7f4c442707` with the gate's refusal passed. Tier 3 refuses none
of the three tests and keeps the edge, on its right side (behind the face),
for each pair owed one:

- the cusp test: 4 facts for its 4 refused pairs, a line along a cylinder;
- the kiss: 4 for 4, a circle along a plane;
- the crossing rims: 9, one per tilt, a cap's rim along the other rod's wall.

These are real bodies on which it keeps a fact.

## Compared with JUNCTION-C

The census's three tests of
`embedchart/a-hole-cut-tangent-to-its-rim-at-a-vertex-pinches-its-cap-and-wall-there-and-neither-is-read`,
asked with the same probes on the order-two merge at `3726d170e0`. They hold
two different refusals.

**The pinch: its own cause, shared with none of the 14.** The cap and the
wall share the rim, and each passes the vertex twice. Both corners are
`Structural`: neither face is read there. 52 pairs in the two `…tangent_to_a_holes_rim…`
tests, and 36 over the file's three strut-vertex tests, of which the census
counts one. No switch here moved any of them.

**At the vertex alone: the two-arc hole's, causes 1 to 3.** 36 pairs in the
two `…tangent_to_a_holes_rim…` tests, a plane's straight edge against the
wall's rim, bending off at 0.40. The order-two branch as it stood certified
none. With every fact assumed, 26 certify. Two of the other 10 are two faces
of one plane (cause 3). The last 8 show a cause the 14 did not:

15. **A rounding's sign stops the order-two reading** (order-two branch). At
    these poses the plane edge's sine off the wall is enclosed in
    `[6·10⁻¹⁷, 2·10⁻⁶]`. That has a strict sign, so `sign_at` reads the edge
    at order one, finds the rate too small to part the pair, and never asks
    order two, which holds. Measured: with order two asked wherever the
    order-one sine is a rounding's size, all 8 certify. The code is the same
    at `489c12dc60`. It is fail-closed: a valid body is refused, and which
    one depends on the last bit of its pose.

The kiss shares nothing with these three. Its edge leaves inside the other
face's corner, and theirs leaves along its rim.

## Local, or a fork

**Local**, since each only reads what DESIGN already allows: 1, 2, 4, 5, 6,
7, 8, 12, 13, 14, 15.

- 4 is the smallest: ask `tied_apart` before the stuck refusal. It is a proof
  on its own, so nothing certifies that it does not prove.
- 13 changes a budget and no meaning. A larger constant is one fix. Another
  is to go on splitting the smaller face's cell when the larger one's is at
  the floor.

**Worth a design round: 3, 9, 10 and 11.**

- **9** needs a new tier-3 fact and a second-order reading over a sector
  rather than along an edge. DESIGN names the contact and both duties, so
  this is how to read it, not whether.
- **10** needs a new kind of separator. DESIGN lets the proof choose any
  function, so the text allows it.
- **3 and 11** ask whether a separator may be zero along a whole edge of
  each face, with the two edges then parted in it. DESIGN says a piece
  touches a separator "only on what is shared". The tied-vertex arm already
  does this at second order. A curved separator that is strict on both faces
  also exists at 11, so the text need not change; the choice is which.

## Why each body is valid

- **Two-arc hole:** the wall's section by the cut plane is `h(1 − cos θ)`
  above the other face's plane, zero only at the vertex.
- **Tilted round:** a plane and a cylinder that cross meet only along their
  section, and that is the shared edge.
- **Ellipse rims, slanted rims:** the two cylinders touch along one ruling
  only. One wall holds the half of it below the vertex and the other the half
  above. Each cap lies in its own rod's disc, which meets the other cylinder
  at the vertex alone. A cap and the wall it bounds meet on their rim.
- **Cusp, kiss:** a line tangent to a circle, and a disc against its tangent
  plane, touch at one point.
- **Tangent site:** the walls stand on opposite sides of `z = 1` and their
  rims cross there at the vertex.
- **Half rod:** two regions of one cylinder that share only their edges.
- **Contact recourse:** a sphere's corner patch touches the plane of the flat
  at the vertex alone.

These are arguments about the surfaces and the test's own pose, not a
certificate. The closed-form volumes agree with them.

## Not measured

- Interval and the other two ε. The census has the five kernel-job tests red
  at all three.
- Any fix for causes 2, 3, 6, 7, 9, 10, 11, 12 and 14.
- `no_body_at_the_crossing_rims…` with the order-two readings: it asks the
  bodies of `rims_crossing…`, which was run.
- The cost of a deeper floor on bodies that refuse anyway.

## Probes

- `embedgate/tangent-at-a-vertex-measure`: `CAD_TANGENT_LOG=<file>` writes
  one JSON line per refused pair, with the geometry at what it shares and
  what each separator read. `CAD_GATE_PASS=1` lets the body finish.
- `embedgate/tangent-at-a-vertex-pinned-measure`: the same on the order-two
  merge, with `CAD_ASSUME_HELD`, `CAD_NO_TIE_OK` and `CAD_UNSTICK`.

Neither is to be merged.
