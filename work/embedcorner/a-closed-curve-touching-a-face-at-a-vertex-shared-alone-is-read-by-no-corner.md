---
id: a-closed-curve-touching-a-face-at-a-vertex-shared-alone-is-read-by-no-corner
kind: issue
title: A closed edge whose one vertex another face touches alone (a plane touching a bore's rim at its seam) is read by no corner: the vertex-alone pair refuses Departure
status: dispatched
opened: 2026-12-04
priority: P1
cost: M
branch: embedcorner/closed-curve-vertex-alone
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

**What would read it: a fork, not yet decided.**
- (A) **A crease plane at a tied vertex**: the plane through the ray
  bisecting the two faces' headings; one face's tied side on it, the
  other face off it but for `V`, its approach along the ray decided at
  second order (its tied side's sagitta across the plane at the tie's
  arm). Needs the wall presented (the join reading above).
- (B) **The carrier arm at second order at a vertex**: `ψ` the wall's
  cylinder; every piece of the cap off it, its side along the ray
  curving off `ψ` at the tie's arm (8142's `curves_off`, at a vertex),
  the other side departing at first order. Needs no wall presentation,
  but a face with a carrier.
They certify different sets (A any two presented faces, B only against
a carrier), so the choice is not this lane's.
