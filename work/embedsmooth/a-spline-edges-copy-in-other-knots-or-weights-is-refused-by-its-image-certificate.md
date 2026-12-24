---
id: a-spline-edges-copy-in-other-knots-or-weights-is-refused-by-its-image-certificate
kind: issue
title: A wall that holds a spline edge in other knots or weights than the edge's own has no certified image of it
status: open
opened: 2026-12-23
priority: P3
cost: M
---

C7 compares each wall with the edge and never with the other wall's copy (`crates/geom-brep/README.md`). Along a line edge that is so. Along a spline edge the comparison with the edge is itself of knots and weights: `PcurveCache::certify` takes an iso line's row as the edge's only where the two hold one knot vector, and one list of weights or a constant weight each (`IsoUnsupported`, "one spline space", `crates/geom-brep/src/pcurve_cache.rs`). So a wall that writes the edge on refined knots, or in proportional weights that are not constant, has no certified image, and the edge has no class from the contact reader.

It refuses and gives no wrong class. A reviewer of PR 10036 drew 3,000 pairs of walls and 743 were refused there.

**The same curve at another rate reads as off the edge.** A copy whose weights are not proportional to the edge's traces the same locus and passes each point at another parameter. So it is off the edge at the edge's own parameter, and the certificate refuses it decided (`ResidualExceeded` at `MapResidual`), as it refuses a copy that leaves the edge. It can't tell the two apart. A loft with such a junction is refused, where main held the junction on one wall and built (PR 10036).

**Who meets it.** A loft's strut whose neighbour was refined at another section's joint: in other knots, or in weights a rounding apart, it is held on one wall (`OneWall::RowNotHeld`, `crates/sweep/src/loft.rs`), and in weights further apart the loft refuses. No loft that reaches either has been built. A file whose surfaces and edge curve hold one row on different knots.

**A cure.** Bound the distance between the row and the edge as two curves at one parameter, on the union of their breakpoints and in homogeneous coordinates, as the contact reader already cuts them. For the same curve at another rate, find the map between the two parameters first, and certify the copy on it.
