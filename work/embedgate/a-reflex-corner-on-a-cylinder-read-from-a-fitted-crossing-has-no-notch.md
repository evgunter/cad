---
id: a-reflex-corner-on-a-cylinder-read-from-a-fitted-crossing-has-no-notch
kind: issue
title: A cylinder wall's reflex corner of a fitted crossing and an ellipse is read at no depth, so unions and differences of two crossing washers are refused
status: open
opened: 2026-12-29
priority: P2
cost: M
---

## Finding

Two thin washers, tilted by 0.5 rad, whose walls cross
(`crates/sweep/tests/a_circle_of_one_radius_elsewhere_is_no_rim.rs`,
`crossing_washers_with_radii_in_band_are_no_rim`). Their union and their
difference, in either operand order, are four bodies the embedding question
refuses at ε 1e-9, all at one edge of two cylinder walls:

- `a ∪ w`, `a − w`: `Uncertified { a: 3v1, b: 14v5, shared: Edge(43v1), arm: Departure, spent: None }`
- `w ∪ a`: the same of `3v1`, `10v5` at `42v1`; `w − a`: of `3v1`, `13v3` at `42v1`.

At an end of the shared edge the first wall has a corner of two curves: the
walls' crossing, which is a fitted curve, and the ellipse the other washer's cap
cuts in it. The two leave the vertex 89.8° apart, and the face is on the outer
side of them, about 270°. `injective::graph_read` decides the ellipse off the
face's side (`Leaves::Reflex`) and types the corner `Structural`, so the pair is
refused at once, in a cell of any size. The corner is no quadrant either.

A reflex corner on a cylinder is read in two pieces (`present_notch`) only where
the shared edge is a conic's arc: the first piece reads that arc continued past
the vertex, and a fitted curve has no form there.

The union and difference in the `a` first order, and `w − a`, were traced; `w ∪ a`
gives the same message. Tried and still refused: PR 12038, PR 12081, PR 12059, and
PR 10438 at `dad0413f21a`, which reads a reflex corner with a curved next edge.

## What it is not

The two intersections of the same washers are refused at the convex side of the
same corner. They want the fold-back of `graph_read` on a cylinder, which leaves
these four refused.

## Next

The face's part of a cell is the cell less the quadrant between the two edges.
Two pieces that cover it without the crossing continued: one read from the
crossing up to the vertex and folded back at the vertex's column, one from the
ellipse, which does run on past the vertex. The cover has to be argued, and the
second piece's zero is the vertex alone.
