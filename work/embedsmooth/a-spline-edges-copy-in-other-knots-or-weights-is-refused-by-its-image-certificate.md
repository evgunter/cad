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

**Who meets it.** A loft's strut whose neighbour was refined at another section's joint: it is held on one wall (`OneWall::RowNotHeld`, `crates/sweep/src/loft.rs`). A file whose surfaces and edge curve hold one row on different knots.

**A cure.** Bound the distance between the row and the edge as two curves at one parameter, on the union of their breakpoints and in homogeneous coordinates, as the contact reader already cuts them.
