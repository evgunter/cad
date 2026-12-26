---
id: a-closed-curve-touching-a-face-at-a-vertex-shared-alone-is-read-by-no-corner
kind: issue
title: A closed edge whose one vertex another face touches alone (a plane touching a bore's rim at its seam) is read by no corner: the vertex-alone pair refuses Departure
status: closed
opened: 2026-12-04
priority: P1
cost: M
branch: embedcorner/closed-curve-vertex-alone
closed: 2026-12-06
---


## Finding

Found tracing the lens unit (`a-lens-whose-two-edges-meet-tangent-at-both-ends-is-read-by-no-corner`)
through the census door (`embedcorner/lens-second-order-measure`, `TMP_LENS`).

A plane touching a bore's rim splits the tube. On the half away from the cap:
- the bore wall's section ellipse is one closed edge (`16v1`, `6v3→6v3`, or
  `15v1` at `2v1`) at the touch point `P`;
- the wall's seam line (`1v1`) ends at `P`;
- the cap's segment touches the wall at `P` alone.

The pair of the wall and the segment, near `P` alone, refuses
`Uncertified { Vertex(P), Departure }` after 260 discharges. The segment is
presented with its corner at `P` (`Zero::Point`, or a `Pair` of them). The
wall is `Local` at every depth: `corner_of` makes no corner of a closed edge
(`re.ends[0] == re.ends[1]`), and no vertex-alone corner reading reads a
closed curve's join against the seam line.

## Evidence

`split_across_a_revolve_seam::a_plane_touching_a_bore_rim_splits_alike_under_either_normal`
and `…_at_its_seam_…`:
- 8 and 4 asks refuse `Vertex(6v3)` / `Vertex(2v1)` `Departure`;
- unchanged by the lens reading;
- e.g. `1v9` (cylinder: `1v1` `1v1→6v3`, `16v1` `6v3→6v3`) against `4v1`
  (plane: `11v5`, `13v5` at `6v3`).

## What a fix needs

A vertex-alone corner of a closed curve's join and a line: the closed curve
read through its own vertex by its closed form (the join's reading in
`present_curved`), the line the corner's other wall, as `present_vertex_corner`
reads a line and a curve.

## Trace (closed-curve-vertex-alone lane, 2026-12-04)

Measured on `embedcorner/closed-curve-vertex-alone-measure` (`TMP_GATE`,
`TMP_LENS`, `TMP_TIES`, `TMP_TIED`; logs in `measure/closed-curve-vertex-alone/`).
The witnesses refuse where the row says: the seam row 2 asks at
`Vertex(6v3)` and 2 at `Vertex(2v1)`, the off-seam row 4 and 4.

**The presentation is not the whole gap.**
- The seam `1v1` is no wall: an edge used twice is no boundary
  (`seam`), and `present_chart` leaves it out of the cell's walls. So
  the wall's cell holds one wall, the closed ellipse `16v1`, and no
  corner. The cells sit at the window's corners `(0, 1)` and `(2π, 1)`
  and never straddle the seam.
- It is `Local` because `sharing` refuses a curve that is not shared
  beside a shared vertex.
- Reading the join as a corner of the edge with itself (`through_of`'s
  conic span, the curve `past` `V`, the join G1 to the band) presents
  it: `Of(Curve(past = V))` at every depth. Nothing then parts the pair
  (277 discharges, still `Vertex(6v3) Departure`). That code is on the
  measure branch only.

**Why no arm reads the pair.** The ties at `6v3` are `[16v1, 11v5]`
(ray `+z`) and `[13v5, 16v1]` (ray `−z`), parting `(cos t, sin t, 0)`:
both tied edges lie in the cut plane. At `P`:
- the wall's tangent half-plane runs down the cylinder (`−y`), the
  cap's out along the plane `y = 1` (`+x`): two half-planes hinged on
  the ray at 90°, a crease, both on the **same** side of the cut plane
  (`tied_side` reads `Negative` for both; the cut plane is the solid's
  own cut face, and both faces belong to one half);
- so 8142's arm (`tied_parted`), whose plane is the tie's ray and
  parting, the two faces on opposite sides of it, refuses, and rightly;
- every plane through `P` that parts the half-planes holds the ray;
  the cap's side along it lies on it, and the wall meets it at `P`
  only along the ellipse, at second order (`−κs²`). First order reads
  no such plane.

**Which reading certifies it: the carrier outcome (Ev, PR 8191, 2026-12-04).**

*The criterion.* In the slice square to the ray, at second order, each face is a half-line leaving its tied side, in direction `w_X` or `w_Y`. The tied sides stand apart by tier 3's parting `d`, times `s²/2`. The faces meet only at `V` exactly when `d` lies outside the cone spanned by `w_X` and `−w_Y`.
- `tied_parted` reads only the part of that set where the faces straddle the plane of the ray and `d`.
- Here both faces lie on one side of that plane, and the criterion still holds.
- Other planes through the ray part the faces, the cap's own among them, each touching the wall at `V` only at second order. Only the plane `tied_parted` builds has both faces on one side.

*Two exact readings of that criterion.*
- **The carrier outcome.** One face's own carrier is the separator, here the wall's cylinder. The other face's point corner departs at first order across its free side, and curves off the carrier along its tied side past the band, at the tie's arm (`curving`, `curves_off`). This is `second_order_edge`'s reading on one side of a corner, a third outcome of `sign_on`'s `Zero::Point` arm.
  - Whenever `d` lies outside the cone, some face's carrier separates. So the reading is exact wherever a face is analytic.
  - It needs only the other face presented.
- **The general tie reading.** `tied_parted` gains a same-side case: the face whose tied side stands past along `d` also leans further along it, with the bend's sign read from the jets. Both faces must be presented, which here needs the closed edge presented as a corner through its own vertex (the join, `84b7973b`).
  - It is exact on any carriers.

*Measured* (measure branch at `5c49f8e1`, `measure/closed-curve-vertex-alone/`).
- **P1.** Every cap piece near `V` is a point corner. Under the cylinder:
  - the free side is decided Positive, with sine narrowing to `[0.996, 1.004]`;
  - the tied side's `κ` is positive on every corner, and `curves_off` at the tie's arm (0.866) holds on all of them (820 and 1640 corners).
- **P2.** 330 ties over the 90-test census:
  - the 42 that `tied_parted` certifies all have two analytic faces;
  - the 4 ties with a non-analytic face never reach it;
  - 4 same-side ties, all in `a_nested_aligned_touch_answers_every_op_but_its_crescent`, are read by no arm.
- **P3.** The join plus the same-side case turns both witness rows `Embedded` at every vertex ask.
- No near miss or `Crosses` check has run on either reading.

*Ruled* (Ev, 2026-12-04, adopting both designers' recommendation): one second-order reading at a tied vertex, the carrier outcome, and `tied_parted` is retired.

*Before `tied_parted` is retired:*
- the carrier outcome must certify all 42 of its pairs;
- the 4 same-side ties must keep their bodies' verdicts (4 `Embedded`, 1 `Crosses`) or move to the right one;
- the near misses refuse by the true sign: the wall's edge bent toward the cap, the cap's edge bent into the bore against a rising wall, and curvatures one band apart both ways.

The join presentation is a separate row.

## Since PR 8469 (2026-12-06)

`a_tied_vertex_is_kept_as_a_fact::a_solid_holding_a_tied_vertex_is_read_at_second_order`'s
bore-rim half 0 now walks this shape to the depth floor:
- the cut face `4v1` against the bore's wall `7v1`, tangent at the vertex
  `7v3` the two share alone;
- `Budget { Depth 40, 4v1, 7v1 }` after 1252 (as built, a hundred out), 1569
  (turned) and 1695 (mirrored) splits.

8469 narrowed `unsigned_against`, so the cut face is no longer typed stuck
there. PR 8188's lens reading does not change it: the face's two pieces at the
vertex against the wall's curve run through it is no lens. The row pins half 0
at that budget refusal. A reading of this touch, or its typing as unread at the
vertex alone, would end the walk.

## Closed (PR 8191)

Read by the tie reading (Ev, 2026-12-06).
- **The join.** The closed curve's join is presented as a corner of the
  edge with itself: `join_of` (`crates/topo/src/injective.rs:8867`),
  `join_smooth` (`:8899`), and `through_of`'s join branch (`:7328`).
- **The crease.** At the touch point the cap and the wall are on one side
  of the tie's plane. That crease is read by `tied_parted`'s same-side
  case (`:1812`, `opening` `:1868`), with the wall's curve as its tied
  side (`tied_curve`, `:2010`). The case reads only where each face
  leaves square to the ray to the band.
- **Measured.** The 16 cap × wall pairs at the touch, asked alone, are
  `Embedded`
  (`crates/sweep/tests/a_tied_vertex_is_kept_as_a_fact.rs`,
  `a_bore_rims_cap_and_wall_asked_alone_are_embedded_at_their_touch`).
  On the base after PR 8469 the whole-body walk reaches this pair, and
  half 0 of `a_solid_holding_a_tied_vertex_is_read_at_second_order`
  stops at `Budget { Depth 40, 4v1, 7v1 }` (above). With this reading
  half 0 is `Embedded` in every pose; with the same-side case switched
  off it falls back to that budget.
  The census, the tour and the mutant table are in the PR.
