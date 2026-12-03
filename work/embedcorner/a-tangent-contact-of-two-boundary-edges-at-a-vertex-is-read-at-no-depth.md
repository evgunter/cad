---
id: a-tangent-contact-of-two-boundary-edges-at-a-vertex-is-read-at-no-depth
kind: issue
title: a cell holding a vertex where two boundary edges of one face meet tangent (a zero-angle corner, or a lens whose two vertices sit at one contact) is read by no presentation, so the walk splits it to the floor and refuses Local
status: parked
opened: 2026-12-02
priority: P0
cost: H
blocked_on: [tier-3-decides-a-tied-vertex-and-keeps-it-as-a-fact, the-second-order-parting-encloses-its-curvatures-tightly-enough-to-certify]
---

## Decided (PR 8059, Ev, 2026-12-03)

The contact is read at second order: half the run squared times the
relative curvature passes by more than the band, with the curvatures
decided apart. Where they are not decided apart, it refuses at once as
ambiguous, naming the contact. Tier 3 decides a tied vertex and keeps
it as a fact; the question reads it from the verdict
(`[topology.tiers]`). The build is cut as:

1. `tier-3-decides-a-tied-vertex-and-keeps-it-as-a-fact`
2. `a-cell-holding-a-tied-vertex-refuses-second-order-at-once` (the interim)
3. `the-second-order-parting-encloses-its-curvatures-tightly-enough-to-certify` (spike)
4. this row: the second-order arm at a vertex, built with EMBEDSMOOTH's
   `the-second-order-arm-certifies-a-declared-wedge-0-edge` (the edge half)
   as one arm

and `a-germs-second-order-sign-is-spelled-twice` beside them.

## Finding

Found by EMBEDCORNER's lane `embedcorner/converging-walls`
(2026-12-02), the remainder of
`a-cell-holding-two-converging-walls-is-left-to-a-smaller-cell-that-never-comes`.
That unit reads a cell holding two walls with no vertex in reach
(`injective.rs`: `beside_line`, `beside_wall`, `graph_beside`), so the
cells beside a tangent contact are read down to the depth where the gap
between the two walls is still wider than their enclosures. The cells
that hold the contact's vertex are read by nothing:

- a zero-angle corner of two curves, `corner_of` finds it and
  `reading` has none for a curve whose other edge is a curve;
- a coordinate line and a curve tangent at the vertex: `leaving` /
  `leaves_line` decide no departure (`Leaves::Undecided`), and the run
  reading is no graph through a cusp;
- a lens whose two edges meet at both ends, the two vertices at one
  contact (a plane touching a bore's rim): `corner_of` returns `None`
  when both ends are in the cell.

So the walk splits every cell holding the vertex to depth 40 and
refuses there, `beside_curve`'s last arm (`Local`) or its unread-corner
arm.

## What a fix needs

A decision first: at `f64` two stored edges tangent at a vertex are
tangent only to rounding, and within about the square root of that
from the vertex the gap between them is below what an enclosure can
tell, so a reading at the vertex has to read the contact at second
order (the two curvatures, decided apart) or the pair refuses typed
there, naming the contact, at once and not at depth 40. Which of the
two is the unit's design question.

## Evidence

Measured on `embedcorner/converging-walls-measure` (census door
`TMP_GATE`, the walls at `beside_curve`'s last arm printed):

- `split_across_a_revolve_seam::a_plane_touching_a_bore_rim_splits_alike_under_either_normal`
  (17 E, 64 R): cylinder cells holding both vertices of the rim circle
  and the touching ellipse, e.g. `6v1` × `16v1` at `5v3`, `6v3`; cell
  `u (0, 0.0015)`, `v (0.9992, 1.0)`.
- `split_across_a_revolve_seam::a_plane_touching_a_bore_rim_at_its_seam_splits_alike_under_either_normal`
  (3 E, 8 R): the same lens at `2v1`, `5v3`.
- `tang_circle_cylinder::parallel_cylinders_that_pierce_build_at_the_closed_form`
  (56 E, 30 R): the plane's circles `8v1` and `10v3` tangent at `9v1`;
  the plane `Structural` at the unread-corner arm at `9v1`, `14v1`,
  `16v1`.
