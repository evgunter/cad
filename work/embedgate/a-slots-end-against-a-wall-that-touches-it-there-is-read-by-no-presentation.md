---
id: a-slots-end-against-a-wall-that-touches-it-there-is-read-by-no-presentation
kind: issue
title: A flat face at a slot's end, where an arc goes on into a straight edge, is presented by nothing against a wall that touches it there alone
status: open
opened: 2026-12-28
priority: P2
---


## Finding

A flat face's corner where an arc goes on into a straight edge along its
tangent, at a vertex the pair shares alone, is presented by neither
`injective::present` nor `injective::rim_read_on`: `present` answers
`Local(None)`, and the second asks the straight edge to leave the arc at order
one. A cell of any size reads the same, so the pair splits to its floor and is
refused, `Departure` at the vertex.

**A body.** A boss with a slot's outline, round end of radius 0.5, on a plate
`z ∈ [−0.5, 0]`, over a bore of radius 0.3 that touches the outline from inside
where the round end meets the straight side:

- the slot's vertices `(0, −1)`, `(0, 0)`, `(−1, 0)`, `(−1, −1)`, the arc from
  `(0, 0)` to `(−1, 0)`, over `z ∈ [0, 1]`;
- the bore about `(−0.3, 0)`, its vertex at the origin.

The union builds and the gate refuses it, `f64`, ε 1e-9, about 20 s. Three pairs
of a flat face and a wall are refused at the origin, each asked alone: the plate's
side of the outline and the bore's ceiling each against the other's wall, and the
slot's straight side against the bore. The gate names another pair first, the
ceiling and the plate's top, which lie in one plane.

## What was tried (2026-12-28)

Reading the arc up to the vertex and then the straight edge itself, as one run,
each by its bend off the wall. It needs no concession of its own, since both are
boundary of the face. With it the three pairs were refused still. The two rims
keep vertices of their own at that point, and at the bore's tier 3 keeps no tie,
nor any edge's side of a face, so there is no fact to hold the side to
(`injective::held_to_facts`). It was taken out again, since it freed nothing.

**Done when** the three pairs are embedded, each asked alone, at 1e-9 and 1e-6.
