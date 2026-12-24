---
id: a-conic-arcs-cover-loses-a-point-past-the-end-of-a-very-short-arc
kind: issue
title: A conic arc's cover reads zero from a point past its end where the arc, or its gap from a whole turn, is very short
status: open
opened: 2026-12-24
priority: P3
cost: M
refs: [ring-paths-conic-arc-floor-is-a-second-spelling-of-the-covers-near]
---


`geom::cover`'s `Arc::near` (`crates/geom/src/cover.rs`, through
`NearSide::over`) asks whether the arc holds the site's azimuth by
`ArcWindow::at_crest` (`crates/geom/src/curves/boxes.rs`), which measures
from the window's middle: `A·cos h − (p·cos m + q·sin m)`. Near an end that
margin shrinks with the arc's half angle `h` (with the gap, on an arc close
to a whole turn), while its rounding and a box's width do not. So past the
end the reading takes the whole conic's clearance, zero on the conic.
`geom::Curve3::distance_within` had the same fault and now reads a side at
each end.

Measured on a circle of radius 2 at ε = 1e-9, from points on the circle past
the arc's start (`arc_cover(..).nearest_from`):

| arc length (rad) | point interval: tells the end from | box 0.01ε wide: tells the end from | `f64`, 5ε past the end |
|---|---|---|---|
| 2e-8 | 115ε | 12,700ε | 0 |
| 1e-6 | 7ε | 12,700ε | 5ε |
| 1e-4 | 0.1ε | 760ε | 5ε |
| 1e-2 | 0.1ε | 7ε | 5ε |
| 1 to 6 | 0.1ε | under 0.3ε | 5ε |
| 2π − 1e-4 | 0.1ε | 760ε | 5ε |
| 2π − 2e-8 | not within 1.4e7ε | not within 1.4e7ε | 0 |

A point interval and `f64` itself lose the shortest arcs and gaps; a box of
any width loses longer ones.

A nearly round ellipse held at its centre does the same, by the same code.
Semi-axes 2 and 2 + d, from points of the ellipse past the arc's start:

| d | arc length (rad) | reading | true distance | read |
|---|---|---|---|---|
| 1e-12 | 2e-8 | `f64` | 5ε | 0 |
| 1e-12 | 1e-6 | box 0.01ε wide | 1000ε | 0 |
| 1e-10 | 1e-2 | box 0.01ε wide | 5ε | 0 |

A floor that reads low is on the safe side of the readers that clear on it
(`containment::arc_distance_floor`, the clearance cell door,
`ring_path::ConicArc::distance_floor` on an ellipse): they clear less.
`cover::arc_nearest`, which the last reads with `sphere_region`'s
`clearance`, takes a circle's distance from `distance_within`, so a circle
there is not affected. Not looked at: `at_crest`'s other readers (an arc's
support and extents), where a crest near an end is misplaced by the same
rounding.

**The fix:** `ArcWindow` reads the crest's side at each end, as
`distance_within` does. Then `cover::arc_nearest` needs no circle arm. The cover is read in hot paths, so measure the cost.
