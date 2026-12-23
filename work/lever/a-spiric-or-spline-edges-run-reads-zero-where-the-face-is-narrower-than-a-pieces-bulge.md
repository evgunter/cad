---
id: a-spiric-or-spline-edges-run-reads-zero-where-the-face-is-narrower-than-a-pieces-bulge
kind: issue
title: A face's run from a spiric or spline edge is read against 64 fattened pieces, and reads zero where the face is narrower than a piece's bulge
status: open
opened: 2026-12-22
priority: P3
cost: M
---


Found while reading an ellipse edge's run as the stations' distance from
the ellipse (`geom::Ellipse::distance_below`, branch
`restfront/ellipse-run`); not changed there.

## What

`BoundaryStations::run_from_edge` (`crates/geom-brep/src/extent.rs`,
`Locus::of`) reads a line, a circle and an ellipse whole. A spiric oval,
a clamped spline and a periodic spline are cut in `2^LOCUS_HALVINGS`
(64) pieces, and a station's distance is the least over the pieces'
covers, each fattened by the piece's bulge. On an oval of radius `r` a
64th of a turn bulges about `r·(2π/64)²/8 ≈ 1.2e-3·r`, so a face
narrower than about that beside the edge reads a run of zero. A spline
piece's cover is its control net's, which is fatter. The bound is from
below, so this loses power and certifies nothing wrongly.

## Owed

First, a body that refuses for it: none is known. Then a bound that does
not depend on the piece count. The near run already has one shape:
`geom_brep::NearRun` cuts the pieces that could hold the nearest point
until the reading settles or the budget is spent
(`crates/geom-brep/src/extent/near_run.rs`). A closed form like the
ellipse's needs a quadratic level function, which neither curve has.
