---
id: a-spline-edges-run-reads-zero-where-the-face-is-narrower-than-a-pieces-cover
kind: issue
title: A face's run from a spline edge is read against 64 pieces' covers, and reads zero where the face is narrower than a cover
status: open
opened: 2026-12-22
priority: P3
cost: M
---

Found while reading an ellipse edge's run as the stations' distance from
the ellipse (`geom::Ellipse::distance_below`); not changed there.

## What

`BoundaryStations::run_from_edge` (`crates/geom-brep/src/extent.rs`,
`Locus::of`) cuts a clamped or a periodic spline in `2^LOCUS_HALVINGS`
(64) pieces, and a station's distance is the least over the pieces'
covers. A spline piece's cover is its control net's, so a station inside
one reads zero. The bound is from below, so this loses power and
certifies nothing wrongly.

Measured on `locus_fuzz`'s random carriers, one station square to the
curve at a share of the curve's size, 60 of each: the reading over the
distance, against a search of the curve.

| off the curve | cubic of 6 points: zeros, median | periodic loop: zeros, median |
|---|---|---|
| 1e-4 | 47, 0 | 59, 0 |
| 1e-3 | 24, 0.24 | 34, 0 |
| 3e-3 | 5, 0.57 | 12, 0.45 |
| 1e-2 | 0, 0.85 | 0, 0.61 |
| 1e-1 | 0, 0.97 | 0, 0.94 |

A spiric oval is pieced too and never read zero there: its median is
0.83 to 0.98 at every offset, and its least 0.008, at stations beside the
curve and off its plane.

## Owed

First, a body that refuses for it: none is known. Then a bound that does
not depend on the piece count. The near run already has one shape:
`geom_brep::NearRun` cuts the pieces that could hold the nearest point
until the reading settles or the budget is spent
(`crates/geom-brep/src/extent/near_run.rs`).
