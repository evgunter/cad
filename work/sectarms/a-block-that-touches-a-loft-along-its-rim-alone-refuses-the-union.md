---
id: a-block-that-touches-a-loft-along-its-rim-alone-refuses-the-union
kind: issue
title: A block that touches a loft along part of its rim alone refuses the union, the wedges' overlap undecided
status: open
opened: 2026-12-26
priority: P2
cost: M
---


The loft of square half-widths 1, 1.4, 1 at z = 0, 1, 2 (degree 2), and a block
x 1..3, y ±0.5, z 2..3, which meets it along part of the top rim and nowhere
else. The union refuses
`ResultInvalid { CoincidentWedgesOverlapUndecided { why: Curved(Unreadable) } }`
in both orders at eps 1e-9 and 1e-6; the other four operations build. Before
PR 11583 it refused earlier, `EdgeInFace { SplineFace }`. The target is what
planes give: two solids that touch, or their refusal.

[The same reading for a cut's two pieces](two-pieces-that-touch-along-a-spline-walls-edge-are-not-read-at-rest.md)
is closed: the gate reads a spline face where the edge's stored image puts the
point. Why it does not here is not traced. A waisted loft (1.4, 1, 1.4) with a
block flush against its rim still refuses `EdgeInFace { SplineFace }`. Found by
the review of PR 11583.
