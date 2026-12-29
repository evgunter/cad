---
id: a-wide-chamfers-row-has-no-proven-length
kind: issue
title: The edge of a wide chamfer beside a ring or a cone is refused, its curve's length having no bound
status: open
priority: P2
cost: S
opened: 2026-12-29
refs: [a-chamfer-along-two-crossing-cylinders-refuses]
---

A chamfer's band can fit and be certified, and one of its two edges still be
refused by the edge's own certificate:

> the lower bound on the spline carrier's length from its metered knot domain is
> below zero (margin −0.0043 m), so the stored interval has no proven metre scale

(`crates/geom-brep/src/certify.rs`). The curve is sound. The bound on its speed
from below is not positive, since the control points of its derivative stand
round zero in some span.

**How often**: of random chamfers beside a cone or a ring at ε = 1e-6, 47 of
about 600 edges (seeds 1 to 3 of the review's `sweep`, on
`canal/probe-rev-band-edge-2`). No fillet's edge was refused so among 588.

**A witness of ordinary size**, whose second edge is refused: a wall of radius 1
about z through the origin, and a ring about (−0.2319, −1.0603, 0.0134) with the
axis (0.1453, 0.2655, 0.9531), radii 0.3498 and 0.2584, the material inside
both, a setback of 0.0330 near (−0.7258, −0.7062, −0.0099).

No chamfer of this kind can be asked for yet, so nobody meets this. It is a
false refusal once chamfers are carved.

## Done when

The bound is read on the pieces of a span where the whole span does not give
one, or the fit hands on a row whose speed it bounds, and the witness certifies.
