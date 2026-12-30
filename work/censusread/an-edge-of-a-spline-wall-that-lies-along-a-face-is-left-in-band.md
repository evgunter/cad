---
id: an-edge-of-a-spline-wall-that-lies-along-a-face-is-left-in-band
kind: issue
title: An edge of a spline wall that lies along a face is left in band, though the two rest
status: open
opened: 2026-12-30
priority: P2
cost: M
refs: [the-gate-reads-no-side-where-an-edge-touches-another-solids-face]
---

**What.** `census::touch_walls` reads a wall of the edge clear of the face by
the face's tangent plane, by the round hollow that the face is the wall of, or
by the place close by where the two have parted (`crates/topo/src/link/README.md`,
*An edge touching a face*). A spline wall that lies along the face, a loft on its
side on a plate or on a rod, parts from it nowhere, and its support is not read
(`cover::face_support_along` has no crests of a spline). So the record of its rim
and the face is `FaceThroughEdgeWedgeUndecided`, where the two rest.

**The same answer elsewhere.** A wall whose bend all but matches the face's, held
by neither the plane nor a sphere's or a cylinder's hollow, parts from it nowhere
close by. A cone along a ruling of a cone's bore is one. So is the rim of a
spheroid's bore a hundredth long, on a ball that bends a two-thousandth more, is
in band at an epsilon of `1e-6`, where the two are never more than a tenth of an
epsilon into each other.

**Repair shape.** A support of the wall along the face's normal, from above and
tight to the band. A net's hull stands off its wall by more than that.

**Why P2.** The refusal is loud, and no operation writes the record: a union of a
loft with a plate or a rod is refused before it (`CurvedBooleanUnsupported`,
`CurvedPierceUnsupported`, `SplineCrossingUnsettled`).
